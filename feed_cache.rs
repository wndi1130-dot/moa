//! 공유 HTTP 연결 풀, 도메인별 적응형 대기, 조건부 GET(ETag/304) 및 디스크 SWR 캐시.
use crate::{FEEDS, discovered_link_ok, is_public_ip, parse, public_link};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs,
    io::{self, Read},
    net::ToSocketAddrs,
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct CachedFeed {
    pub checked: String,
    #[serde(default)]
    pub checked_epoch: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
    #[serde(default)]
    pub items: Vec<Value>,
}

#[derive(Default)]
struct HostGate {
    next_allowed: Option<Instant>,
    backoff_ms: u64,
}

struct PageCacheEntry {
    at: Instant,
    body: String,
}

#[derive(Default)]
struct DiskState {
    loaded_root: Option<PathBuf>,
    feeds: HashMap<String, CachedFeed>,
    rev: u64,
}

fn epoch_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn http_agent() -> Result<&'static ureq::Agent, String> {
    static AGENT: OnceLock<Result<ureq::Agent, String>> = OnceLock::new();
    match AGENT.get_or_init(|| {
        let tls = native_tls::TlsConnector::new()
            .map_err(|_| "보안 연결을 초기화하지 못했습니다".to_string())?;
        Ok(ureq::AgentBuilder::new()
            .tls_connector(Arc::new(tls))
            .resolver(|addr: &str| {
                let addrs: Vec<_> = addr.to_socket_addrs()?.collect();
                if addrs.is_empty() || addrs.iter().any(|sa| !is_public_ip(sa.ip())) {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "사설 또는 예약 IP 연결이 차단되었습니다",
                    ));
                }
                Ok(addrs)
            })
            .redirects(0)
            .timeout_connect(Duration::from_secs(5))
            .timeout(Duration::from_secs(12))
            .max_idle_connections(16)
            .max_idle_connections_per_host(6)
            .user_agent("ContestDay/1.0 (personal deadline calendar)")
            .build())
    }) {
        Ok(a) => Ok(a),
        Err(e) => Err(e.clone()),
    }
}

fn host_of(url: &str) -> &str {
    url.strip_prefix("https://")
        .and_then(|s| s.split('/').next())
        .unwrap_or("")
}

fn gates() -> &'static Mutex<HashMap<String, HostGate>> {
    static GATES: OnceLock<Mutex<HashMap<String, HostGate>>> = OnceLock::new();
    GATES.get_or_init(Mutex::default)
}

fn reserve_host_slot(host: &str) {
    let min_gap_ms = if host == "www.wevity.com" { 380 } else { 0 };
    if min_gap_ms == 0 {
        return;
    }
    loop {
        let wait = {
            let mut map = gates().lock().unwrap_or_else(|e| e.into_inner());
            let g = map.entry(host.to_string()).or_default();
            let now = Instant::now();
            match g.next_allowed {
                Some(t) if t > now => Some(t.duration_since(now)),
                _ => {
                    let gap = min_gap_ms.max(g.backoff_ms);
                    g.next_allowed = Some(now + Duration::from_millis(gap));
                    None
                }
            }
        };
        let Some(delay) = wait else {
            return;
        };
        std::thread::sleep(delay);
    }
}

fn note_host_status(host: &str, status: u16) {
    if host != "www.wevity.com" && status != 429 && status != 403 {
        return;
    }
    let mut map = gates().lock().unwrap_or_else(|e| e.into_inner());
    let g = map.entry(host.to_string()).or_default();
    if status == 429 || status == 403 {
        g.backoff_ms = if g.backoff_ms == 0 {
            2500
        } else {
            (g.backoff_ms * 2).min(20_000)
        };
        g.next_allowed = Some(Instant::now() + Duration::from_millis(g.backoff_ms));
    } else if status < 400 {
        g.backoff_ms = 0;
    }
}

fn store_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Moa").join("cache"))
}

fn store_lock() -> &'static Mutex<DiskState> {
    static STORE: OnceLock<Mutex<DiskState>> = OnceLock::new();
    STORE.get_or_init(Mutex::default)
}

fn ensure_loaded<'a>(
    st: &'a mut DiskState,
    root: &Option<PathBuf>,
) -> &'a mut HashMap<String, CachedFeed> {
    if &st.loaded_root != root {
        st.feeds.clear();
        if let Some(dir) = root
            && let Ok(bytes) = fs::read(dir.join("feeds_cache.json"))
            && let Ok(parsed) = serde_json::from_slice::<HashMap<String, CachedFeed>>(&bytes)
        {
            st.feeds = parsed;
        }
        st.loaded_root = root.clone();
    }
    &mut st.feeds
}

fn persist_lock() -> &'static Mutex<u64> {
    static PERSIST: OnceLock<Mutex<u64>> = OnceLock::new();
    PERSIST.get_or_init(Mutex::default)
}

fn persist_map(dir: &PathBuf, rev: u64, map: &HashMap<String, CachedFeed>) {
    let mut written_rev = persist_lock().lock().unwrap_or_else(|e| e.into_inner());
    if rev <= *written_rev {
        return;
    }
    if fs::create_dir_all(dir).is_err() {
        return;
    }
    let Ok(json) = serde_json::to_vec(map) else {
        return;
    };
    let tmp = dir.join(format!("feeds_cache.{}.{rev}.pending", std::process::id()));
    let dst = dir.join("feeds_cache.json");
    let ok = (|| -> std::io::Result<()> {
        let mut f = fs::File::create(&tmp)?;
        std::io::Write::write_all(&mut f, &json)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, &dst)
    })()
    .is_ok();
    if ok {
        *written_rev = rev;
    } else {
        let _ = fs::remove_file(&tmp);
    }
}

pub fn read_cached_feed(key: &str) -> Option<CachedFeed> {
    let root = store_dir();
    let mut lock = store_lock().lock().unwrap_or_else(|e| e.into_inner());
    ensure_loaded(&mut lock, &root).get(key).cloned()
}

pub fn read_all_cached() -> HashMap<String, CachedFeed> {
    let root = store_dir();
    let mut lock = store_lock().lock().unwrap_or_else(|e| e.into_inner());
    ensure_loaded(&mut lock, &root).clone()
}

fn save_cached_feed(key: &str, entry: CachedFeed) {
    let root = store_dir();
    let (rev, snapshot) = {
        let mut lock = store_lock().lock().unwrap_or_else(|e| e.into_inner());
        let _ = ensure_loaded(&mut lock, &root);
        lock.feeds.insert(key.to_string(), entry);
        lock.rev = lock.rev.saturating_add(1);
        (lock.rev, lock.feeds.clone())
    };
    if let Some(dir) = root {
        std::thread::spawn(move || persist_map(&dir, rev, &snapshot));
    }
}

pub enum FetchOutcome {
    Fresh {
        items: Vec<Value>,
        etag: Option<String>,
        last_modified: Option<String>,
    },
    NotModified,
}

fn resolve_same_host_redirect(current: &str, location: &str) -> Option<String> {
    let loc = location.trim();
    if loc.is_empty() || loc.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    let host = host_of(current);
    if host.is_empty() {
        return None;
    }
    let next = if loc.starts_with("https://") {
        loc.to_string()
    } else if let Some(rest) = loc.strip_prefix("//") {
        format!("https://{rest}")
    } else if loc.starts_with('/') {
        format!("https://{host}{loc}")
    } else if loc.starts_with('?') {
        let base_path = current
            .strip_prefix(&format!("https://{host}"))
            .unwrap_or("/")
            .split('?')
            .next()
            .unwrap_or("/");
        let slash = if base_path.starts_with('/') { "" } else { "/" };
        format!("https://{host}{slash}{base_path}{loc}")
    } else if loc.contains("://") || loc.contains(':') {
        return None;
    } else {
        let clean = loc.trim_start_matches("./");
        let path_part = current.split('?').next().unwrap_or(current);
        let dir = path_part
            .rsplit_once('/')
            .filter(|(prefix, _)| prefix.len() >= "https://".len() + host.len())
            .map(|(prefix, _)| prefix)
            .unwrap_or(path_part.trim_end_matches('/'));
        format!("{dir}/{clean}")
    };
    (host_of(&next) == host).then_some(next)
}

fn fetch_url_with_policy(
    key: Option<&str>,
    url: &str,
    etag: Option<&str>,
    last_modified: Option<&str>,
    allow_discovered: bool,
) -> Result<(u16, Option<String>, Option<String>, String), String> {
    let mut cur_url = url.to_string();
    for hop in 0..=2 {
        let ok = public_link(&cur_url) || (allow_discovered && discovered_link_ok(&cur_url));
        if !ok {
            return Err("공개 목록의 주소만 열 수 있습니다".into());
        }
        let host = host_of(&cur_url);
        reserve_host_slot(host);
        let agent = http_agent()?;
        let call_res = if hop == 0 {
            match key {
                Some("thinkgood") => agent
                    .post(&cur_url)
                    .set(
                        "Referer",
                        "https://www.thinkcontest.com/thinkgood/user/contest/index.do",
                    )
                    .set("Content-Type", "application/json; charset=UTF-8")
                    .send_string(
                        &json!({
                            "recordsPerPage": 25,
                            "currentPageNo": 1,
                            "contest_field": "",
                            "host_organ": "",
                            "enter_qualified": "",
                            "award_size": "",
                            "searchStatus": "Y",
                            "sidx": "",
                            "sord": ""
                        })
                        .to_string(),
                    ),
                Some("allcon") => agent
                    .post(&cur_url)
                    .set("Referer", "https://www.all-con.co.kr/list/contest/1")
                    .set(
                        "Content-Type",
                        "application/x-www-form-urlencoded; charset=UTF-8",
                    )
                    .send_string("page=1&stx=&sfl=&rows=30&t=1"),
                _ => {
                    let mut req = agent.get(&cur_url);
                    if key == Some("campuspick") || host == "api2.campuspick.com" {
                        req = req
                            .set("Origin", "https://www.campuspick.com")
                            .set("Referer", "https://www.campuspick.com/");
                    }
                    if let Some(e) = etag {
                        req = req.set("If-None-Match", e);
                    }
                    if let Some(lm) = last_modified {
                        req = req.set("If-Modified-Since", lm);
                    }
                    req.call()
                }
            }
        } else {
            agent.get(&cur_url).call()
        };
        let resp = match call_res {
            Ok(r) => r,
            Err(ureq::Error::Status(s, _)) => {
                note_host_status(host, s);
                if s == 304 {
                    return Ok((304, None, None, String::new()));
                }
                return Err(format!("공고 사이트 응답 {s}"));
            }
            Err(_) => return Err("연결 실패 또는 시간 초과".into()),
        };
        let status = resp.status();
        note_host_status(host, status);
        if matches!(status, 301 | 302 | 303 | 307 | 308)
            && hop < 2
            && key.is_none()
            && let Some(loc) = resp.header("Location")
            && let Some(next) = resolve_same_host_redirect(&cur_url, loc)
        {
            cur_url = next;
            continue;
        }
        if status == 304 {
            return Ok((304, None, None, String::new()));
        }
        if status != 200 {
            return Err(format!("응답 {status}"));
        }
        let new_etag = resp.header("ETag").map(|v| v.to_string());
        let new_lm = resp.header("Last-Modified").map(|v| v.to_string());
        let mut raw = String::new();
        resp.into_reader()
            .take(4_000_001)
            .read_to_string(&mut raw)
            .map_err(|_| "응답을 읽지 못했습니다")?;
        if raw.len() > 4_000_000 {
            return Err("응답 용량 초과".into());
        }
        return Ok((200, new_etag, new_lm, raw));
    }
    Err("리다이렉트 횟수 초과".into())
}

pub fn fetch_url_conditional(
    url: &str,
    etag: Option<&str>,
    last_modified: Option<&str>,
) -> Result<(u16, Option<String>, Option<String>, String), String> {
    fetch_url_with_policy(None, url, etag, last_modified, false)
}

pub fn fetch_feed_conditional(
    key: &str,
    url: &str,
    etag: Option<&str>,
    last_modified: Option<&str>,
) -> Result<(u16, Option<String>, Option<String>, String), String> {
    fetch_url_with_policy(Some(key), url, etag, last_modified, false)
}

/// 네트워크 호출 없이 로컬 디스크 SWR 캐시만 조회한다.
pub fn query_feed_disk_only(key: &str, max_swr_secs: u64) -> Option<Value> {
    let c = read_cached_feed(key)?;
    let now_s = epoch_now();
    if now_s.saturating_sub(c.checked_epoch) <= max_swr_secs
        && (!c.items.is_empty() || key == "daker")
    {
        Some(json!({
            "items": c.items,
            "checked": c.checked,
            "cached": true,
            "revalidating": now_s.saturating_sub(c.checked_epoch) > 300
        }))
    } else {
        None
    }
}

pub fn query_feed_with_disk(key: &str, allow_swr: bool, max_swr_secs: u64) -> Value {
    if allow_swr && let Some(cached) = query_feed_disk_only(key, max_swr_secs) {
        return cached;
    }
    let existing = read_cached_feed(key);
    let now_s = epoch_now();
    let Some(url) = FEEDS.iter().find(|f| f.0 == key).map(|f| f.1) else {
        return json!({ "error": "지원하지 않는 목록" });
    };
    let (etag, lm) = existing
        .as_ref()
        .map(|c| (c.etag.as_deref(), c.last_modified.as_deref()))
        .unwrap_or((None, None));

    match fetch_feed_conditional(key, url, etag, lm) {
        Ok((304, _, _, _)) => {
            if let Some(mut prev) = existing {
                let checked = Utc::now().to_rfc3339();
                prev.checked = checked.clone();
                prev.checked_epoch = now_s;
                let items = prev.items.clone();
                save_cached_feed(key, prev);
                return json!({
                    "items": items,
                    "checked": checked,
                    "notModified": true
                });
            }
            match crate::query(key) {
                Ok(items) => {
                    let checked = Utc::now().to_rfc3339();
                    save_cached_feed(
                        key,
                        CachedFeed {
                            checked: checked.clone(),
                            checked_epoch: now_s,
                            etag: None,
                            last_modified: None,
                            items: items.clone(),
                        },
                    );
                    json!({ "items": items, "checked": checked })
                }
                Err(e) => json!({ "error": e }),
            }
        }
        Ok((200, new_etag, new_lm, raw)) => match parse(key, &raw, Utc::now()) {
            Ok(items) => {
                let checked = Utc::now().to_rfc3339();
                save_cached_feed(
                    key,
                    CachedFeed {
                        checked: checked.clone(),
                        checked_epoch: now_s,
                        etag: new_etag,
                        last_modified: new_lm,
                        items: items.clone(),
                    },
                );
                json!({ "items": items, "checked": checked })
            }
            Err(e) => json!({ "error": e }),
        },
        Ok((s, _, _, _)) => json!({ "error": format!("응답 {s}") }),
        Err(e) => json!({ "error": e }),
    }
}

fn fetch_page_cached(url: &str, allow_discovered: bool) -> Result<String, String> {
    static PAGES: OnceLock<Mutex<HashMap<String, PageCacheEntry>>> = OnceLock::new();
    let cache = PAGES.get_or_init(Mutex::default);
    {
        let lock = cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = lock.get(url)
            && entry.at.elapsed() < Duration::from_secs(600)
        {
            return Ok(entry.body.clone());
        }
    }
    let (_, _, _, raw) = fetch_url_with_policy(None, url, None, None, allow_discovered)?;
    let mut lock = cache.lock().unwrap_or_else(|e| e.into_inner());
    if lock.len() >= 64 {
        lock.retain(|_, v| v.at.elapsed() < Duration::from_secs(600));
        while lock.len() >= 64 {
            let Some(oldest) = lock
                .iter()
                .min_by_key(|(_, v)| v.at)
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            lock.remove(&oldest);
        }
    }
    lock.insert(
        url.to_string(),
        PageCacheEntry {
            at: Instant::now(),
            body: raw.clone(),
        },
    );
    Ok(raw)
}

pub fn public_page_cached(url: &str) -> Result<String, String> {
    fetch_page_cached(url, false)
}

pub fn public_discovered_page_cached(url: &str) -> Result<String, String> {
    fetch_page_cached(url, true)
}

pub fn search_cached_or_snapshot(query: &str, limit: usize) -> Vec<Value> {
    let q = query.trim().to_lowercase();
    let disk = read_all_cached();
    let mut pool: Vec<(String, Value)> = Vec::new();
    if !disk.is_empty() {
        for (k, feed) in disk {
            if !FEEDS.iter().any(|(fk, _)| *fk == k) {
                continue;
            }
            for item in feed.items {
                pool.push((k.clone(), item));
            }
        }
    } else if let Ok(snapshot) =
        serde_json::from_str::<HashMap<String, CachedFeed>>(include_str!("첫실행.json"))
    {
        for (k, feed) in snapshot {
            for item in feed.items {
                pool.push((k.clone(), item));
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for (src, item) in pool {
        let title = item["title"].as_str().unwrap_or("");
        let info = item["info"].as_str().unwrap_or("");
        let link = item["link"].as_str().unwrap_or("");
        if link.is_empty() {
            continue;
        }
        if !(q.is_empty()
            || title.to_lowercase().contains(&q)
            || info.to_lowercase().contains(&q)
            || src.to_lowercase().contains(&q))
        {
            continue;
        }
        if !seen.insert(link.to_string()) {
            continue;
        }
        let mut row = item.clone();
        row["sourceKey"] = json!(src);
        out.push(row);
    }
    out.sort_by(|a, b| {
        let da = a["date"].as_str().unwrap_or("9999-12-31");
        let db = b["date"].as_str().unwrap_or("9999-12-31");
        let ea = da.is_empty();
        let eb = db.is_empty();
        ea.cmp(&eb).then_with(|| da.cmp(db))
    });
    out.truncate(limit);
    out
}
