#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
use contest_day::{
    FEEDS,
    contract::{INSTANCE_ID, VERSION, contract_json},
    feed_cache::{query_feed_disk_only, query_feed_with_disk},
};
use serde_json::json;
use std::{
    collections::HashMap,
    io::Read,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tiny_http::{Header, Request, Response, Server};
#[cfg(windows)]
mod window;
mod workers;
#[cfg(not(feature = "preview"))]
const HOST: &str = "127.0.0.1:43781";
#[cfg(not(feature = "preview"))]
const ORIGIN: &str = "http://127.0.0.1:43781";
#[cfg(feature = "preview")]
const HOST: &str = "127.0.0.1:43782";
#[cfg(feature = "preview")]
const ORIGIN: &str = "http://127.0.0.1:43782";
type Cache = Arc<Mutex<HashMap<String, (Instant, String)>>>;
fn send(req: Request, status: u16, kind: &str, body: impl Into<String>) {
    let mut res = Response::from_string(body).with_status_code(status);
    for (key, val) in [
        ("Content-Type", kind),
        ("Cache-Control", "no-store"),
        ("X-Content-Type-Options", "nosniff"),
        ("Referrer-Policy", "no-referrer"),
        (
            "Content-Security-Policy",
            "default-src 'self'; base-uri 'none'; object-src 'none'; frame-ancestors 'none'; form-action 'none'; style-src 'self' 'unsafe-inline'; connect-src 'self'",
        ),
    ] {
        res.add_header(Header::from_bytes(key, val).unwrap());
    }
    let _ = req.respond(res);
}
fn allowed(r: &Request) -> bool {
    let path = r.url().split('?').next().unwrap_or(r.url());
    (r.method().as_str() == "GET"
        || (r.method().as_str() == "POST"
            && matches!(
                path,
                "/journal" | "/brief" | "/compare" | "/inspect" | "/notify"
            )))
        && r.headers()
            .iter()
            .any(|h| h.field.equiv("Host") && h.value.as_str() == HOST)
        && !r
            .headers()
            .iter()
            .any(|h| h.field.equiv("Origin") && h.value.as_str() != ORIGIN)
}
fn answer(mut req: Request, cache: &Cache, test: bool) {
    let txt = "text/plain; charset=utf-8";
    let js = "application/javascript; charset=utf-8";
    let json_type = "application/json; charset=utf-8";
    let full = req.url().to_string();
    let (file, qs) = full.split_once('?').unwrap_or((&full, ""));
    match file {
        "/" => send(
            req,
            200,
            "text/html; charset=utf-8",
            include_str!("화면.html"),
        ),
        "/ui.css" => send(
            req,
            200,
            "text/css; charset=utf-8",
            concat!(
                include_str!("화면.css"),
                "\n",
                include_str!("유리.css"),
                "\n",
                include_str!("시간표.css"),
                "\n",
                include_str!("마감.css"),
                "\n",
                include_str!("워커.css"),
                "\n",
                include_str!("기간.css")
            ),
        ),
        "/data.js" => send(
            req,
            200,
            js,
            concat!(
                include_str!("일정.js"),
                "\nconst FIRST = ",
                include_str!("첫실행.json"),
                ";\n"
            ),
        ),
        "/app.js" => send(
            req,
            200,
            js,
            concat!(
                include_str!("lookup.js"),
                "\n",
                include_str!("모집.js"),
                "\n",
                include_str!("달력.js"),
                "\n",
                include_str!("주간.js"),
                "\n",
                include_str!("시간표.js"),
                "\n",
                include_str!("마감.js"),
                "\n",
                include_str!("워커.js"),
                "\n",
                include_str!("기간.js"),
                "\nsetupWeek();"
            ),
        ),
        "/brief" | "/compare" | "/inspect" => workers::handle(req, cache.clone(), test),
        "/notify" => handle_notify(req, test),
        "/contract" => send(req, 200, json_type, contract_json().to_string()),
        "/journal" => {
            if !req
                .headers()
                .iter()
                .any(|h| h.field.equiv("X-Calendar") && h.value.as_str() == VERSION)
            {
                return send(req, 403, txt, "로컬 창에서만 가능합니다");
            }
            let Ok(dir) = contest_day::journal::location(test) else {
                return send(req, 500, txt, "저장 경로 없음");
            };
            if req.method().as_str() == "POST" {
                if !req
                    .headers()
                    .iter()
                    .any(|h| h.field.equiv("Origin") && h.value.as_str() == ORIGIN)
                    || !matches!(req.body_length(), Some(1..=32768))
                {
                    return send(req, 400, txt, "입력 확인 필요");
                }
                std::thread::spawn(move || {
                    let mut body = Vec::new();
                    if req.as_reader().take(32769).read_to_end(&mut body).is_err() {
                        return send(req, 400, txt, "입력 오류");
                    }
                    let Ok(item) = serde_json::from_slice(&body) else {
                        return send(req, 400, txt, "형식 오류");
                    };
                    match contest_day::journal::record(&dir, item) {
                        Ok(row) => send(req, 200, json_type, row.to_string()),
                        Err(e) => send(req, 409, json_type, json!({"error":e}).to_string()),
                    }
                });
            } else {
                match contest_day::journal::list(&dir) {
                    Ok(items) => send(req, 200, json_type, json!({"items":items}).to_string()),
                    Err(e) => send(req, 500, json_type, json!({"error":e}).to_string()),
                }
            }
        }
        "/system" => send(req, 200, txt, VERSION),
        "/instance" => send(req, 200, txt, if test { "test" } else { INSTANCE_ID }),
        "/favicon.ico" | "/moa.png" => {
            let (icon, mime): (&[u8], &str) = if file == "/moa.png" {
                (
                    include_bytes!(concat!(env!("OUT_DIR"), "/moa.png")),
                    "image/png",
                )
            } else {
                (
                    include_bytes!(concat!(env!("OUT_DIR"), "/moa.ico")),
                    "image/x-icon",
                )
            };
            let mut result = Response::from_data(icon);
            result.add_header(Header::from_bytes("Content-Type", mime).unwrap());
            result
                .add_header(Header::from_bytes("Cache-Control", "private, max-age=3600").unwrap());
            let _ = req.respond(result);
        }
        #[cfg(all(windows, feature = "preview"))]
        path if path == std::hint::black_box("/test-level") => send(
            req,
            200,
            txt,
            window::TEST_LEVEL
                .load(std::sync::atomic::Ordering::Relaxed)
                .to_string(),
        ),
        _ => {
            let Some(key) = file
                .strip_prefix("/feed/")
                .filter(|k| FEEDS.iter().any(|v| v.0 == *k))
            else {
                return send(req, 404, txt, "없는 주소");
            };
            if !req
                .headers()
                .iter()
                .any(|h| h.field.equiv("X-Calendar") && h.value.as_str() == VERSION)
            {
                return send(req, 403, txt, "로컬 화면에서만 사용 가능합니다");
            }
            let cache_hdr = req
                .headers()
                .iter()
                .find(|h| h.field.equiv("X-Moa-Cache"))
                .map(|h| h.value.as_str())
                .unwrap_or("");
            let allow_swr = cache_hdr == "swr" || qs.split('&').any(|p| p == "swr=1");
            let force_live = cache_hdr == "force" || qs.split('&').any(|p| p == "force=1");
            let mut lock = cache.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((t, data)) = lock.get(key) {
                if data.is_empty() {
                    if t.elapsed() < Duration::from_secs(30) {
                        return send(req, 409, txt, "확인 중");
                    }
                    lock.remove(key);
                } else if !force_live && t.elapsed() < Duration::from_secs(75) {
                    return send(req, 200, json_type, data.clone());
                }
            }
            if allow_swr {
                drop(lock);
                if let Some(val) = query_feed_disk_only(key, 86400) {
                    let s = val.to_string();
                    if val.get("revalidating").and_then(|v| v.as_bool()) != Some(true) {
                        cache
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .insert(key.to_string(), (Instant::now(), s.clone()));
                    }
                    return send(req, 200, json_type, s);
                }
                lock = cache.lock().unwrap_or_else(|e| e.into_inner());
                if let Some((t, data)) = lock.get(key)
                    && data.is_empty()
                    && t.elapsed() < Duration::from_secs(30)
                {
                    return send(req, 409, txt, "확인 중");
                }
            }
            lock.insert(key.to_string(), (Instant::now(), String::new()));
            drop(lock);
            let key = key.to_string();
            let cache = cache.clone();
            std::thread::spawn(move || {
                struct InflightGuard(Cache, String, bool);
                impl Drop for InflightGuard {
                    fn drop(&mut self) {
                        if !self.2 {
                            let mut g = self.0.lock().unwrap_or_else(|e| e.into_inner());
                            if g.get(&self.1).is_some_and(|(_, d)| d.is_empty()) {
                                g.remove(&self.1);
                            }
                        }
                    }
                }
                let mut guard = InflightGuard(cache.clone(), key.clone(), false);
                let val = query_feed_with_disk(&key, false, 0);
                let data = val.to_string();
                let mut g = cache.lock().unwrap_or_else(|e| e.into_inner());
                if val.get("error").is_none() {
                    g.insert(key, (Instant::now(), data.clone()));
                } else if g.get(&key).is_some_and(|(_, d)| d.is_empty()) {
                    g.remove(&key);
                }
                drop(g);
                guard.2 = true;
                send(req, 200, json_type, data);
            });
        }
    }
}
fn handle_notify(mut req: Request, test: bool) {
    let json_type = "application/json; charset=utf-8";
    if test || !cfg!(windows) {
        return send(req, 200, json_type, r#"{"sent":false,"reason":"disabled"}"#);
    }
    if !req
        .headers()
        .iter()
        .any(|h| h.field.equiv("X-Calendar") && h.value.as_str() == VERSION)
        || !req
            .headers()
            .iter()
            .any(|h| h.field.equiv("Origin") && h.value.as_str() == ORIGIN)
        || !matches!(req.body_length(), Some(1..=2048))
    {
        return send(req, 403, json_type, r#"{"sent":false}"#);
    }
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct NotifyItem {
        summary: String,
    }
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct NotifyReq {
        today: String,
        items: Vec<NotifyItem>,
    }
    let mut body = Vec::new();
    if req.as_reader().take(2049).read_to_end(&mut body).is_err() {
        return send(req, 400, json_type, r#"{"sent":false}"#);
    }
    let Ok(parsed) = serde_json::from_slice::<NotifyReq>(&body) else {
        return send(req, 400, json_type, r#"{"sent":false}"#);
    };
    if chrono::NaiveDate::parse_from_str(&parsed.today, "%Y-%m-%d").is_err()
        || parsed.items.is_empty()
        || parsed.items.len() > 5
        || parsed
            .items
            .iter()
            .any(|x| x.summary.chars().any(char::is_control))
    {
        return send(req, 400, json_type, r#"{"sent":false}"#);
    }
    #[cfg(windows)]
    {
        let items: Vec<String> = parsed.items.into_iter().map(|x| x.summary).collect();
        let sent = spawn_daily_toast(&parsed.today, &items);
        send(req, 200, json_type, json!({ "sent": sent }).to_string())
    }
    #[cfg(not(windows))]
    send(req, 200, json_type, r#"{"sent":false}"#)
}
#[cfg(windows)]
fn spawn_daily_toast(today: &str, items: &[String]) -> bool {
    let Some(dir) =
        std::env::var_os("LOCALAPPDATA").map(|p| std::path::PathBuf::from(p).join("Moa"))
    else {
        return false;
    };
    let stamp = dir.join("notify_last.txt");
    if std::fs::read_to_string(&stamp).is_ok_and(|s| s.trim() == today) {
        return false;
    }
    let esc_xml = |s: &str| -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    };
    let title = format!("모아 · 3일 내 공모전 마감 {}건", items.len());
    let detail = items
        .iter()
        .take(3)
        .map(|i| esc_xml(i))
        .collect::<Vec<_>>()
        .join(" / ");
    let xml = format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual></toast>",
        esc_xml(&title),
        detail
    );
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let ps_cmd = "$x=[Windows.Data.Xml.Dom.XmlDocument,Windows.Data.Xml.Dom.XmlDocument,ContentType=WindowsRuntime]::new();$x.LoadXml($env:MOA_TOAST_XML);$n=[Windows.UI.Notifications.ToastNotification,Windows.UI.Notifications,ContentType=WindowsRuntime]::new($x);[Windows.UI.Notifications.ToastNotificationManager,Windows.UI.Notifications,ContentType=WindowsRuntime]::CreateToastNotifier('{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\\WindowsPowerShell\\v1.0\\powershell.exe').Show($n)";
    let ok = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            ps_cmd,
        ])
        .env("MOA_TOAST_XML", xml)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .is_ok();
    if ok && std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::write(&stamp, today);
    }
    ok
}
fn already_serving() -> bool {
    let mut body = String::new();
    ureq::get(&format!("{ORIGIN}/instance"))
        .timeout(Duration::from_secs(2))
        .call()
        .is_ok_and(|r| {
            r.into_reader().take(40).read_to_string(&mut body).is_ok() && body == "moa-desktop-2"
        })
}
#[cfg(windows)]
fn open_external(url: &str, failed: bool) {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            hwnd: usize,
            verb: *const u16,
            file: *const u16,
            params: *const u16,
            dir: *const u16,
            show: i32,
        ) -> isize;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(parent: usize, msg: *const u16, title: *const u16, flags: u32) -> i32;
    }
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    let null = std::ptr::null();
    // UTF-16 buffers remain valid throughout these synchronous Windows calls.
    unsafe {
        if failed
            || ShellExecuteW(0, wide("open").as_ptr(), wide(url).as_ptr(), null, null, 1) <= 32
        {
            let m = if failed {
                "공모전 달력 전용 주소가 사용 중입니다. 잠시 뒤 다시 실행해 주세요."
            } else {
                "브라우저에서 http://127.0.0.1:43781 을 여세요."
            };
            MessageBoxW(0, wide(m).as_ptr(), wide("공모전 달력").as_ptr(), 48);
        }
    }
}
#[cfg(not(windows))]
fn open_external(_url: &str, _failed: bool) {
    println!("{ORIGIN}");
}
fn main() {
    let silent = std::env::args().any(|a| a == "--test-server");
    let smoke = std::env::args().any(|a| a == "--smoke-window");
    let browser = std::env::args().any(|a| a == "--browser");
    let server = match Server::http(HOST) {
        Ok(server) => Some(server),
        Err(_) => {
            if silent || smoke {
                std::process::exit(2)
            }
            if !already_serving() {
                open_external(ORIGIN, true);
                return;
            }
            #[cfg(windows)]
            if !browser {
                for _ in 0..12 {
                    if window::activate() {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(80));
                }
                // Already running in browser mode, or the native window failed to initialize.
                open_external(ORIGIN, false);
                return;
            }
            None
        }
    };
    #[cfg(windows)]
    if !silent && !browser {
        let alive = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let handle = server.map(|server| {
            let flag = alive.clone();
            std::thread::spawn(move || serve(server, smoke, Some(flag)))
        });
        if let Err(e) = window::launch(smoke) {
            if smoke {
                eprintln!("{e}");
                std::process::exit(5)
            }
            alive.store(false, std::sync::atomic::Ordering::Relaxed);
            open_external(ORIGIN, false);
            if let Some(handle) = handle {
                let _ = handle.join();
            }
        }
        return;
    }
    if !silent {
        open_external(ORIGIN, false)
    }
    if let Some(server) = server {
        serve(server, silent, None)
    }
}
fn serve(server: Server, silent: bool, native: Option<Arc<std::sync::atomic::AtomicBool>>) {
    let cache = Cache::default();
    let mut last = Instant::now();
    while native
        .as_ref()
        .is_some_and(|v| v.load(std::sync::atomic::Ordering::Relaxed))
        || last.elapsed() < Duration::from_secs(if silent { 70 } else { 240 })
    {
        match server.recv_timeout(Duration::from_secs(2)) {
            Ok(Some(r)) if allowed(&r) => {
                if matches!(r.url(), "/" | "/system" | "/journal") {
                    last = Instant::now()
                }
                answer(r, &cache, silent)
            }
            Ok(Some(r)) => send(r, 403, "text/plain", "Forbidden"),
            Ok(None) => {}
            Err(_) => break,
        }
    }
}
