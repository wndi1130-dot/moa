pub mod contract;
pub mod detail_extract;
pub mod feed_cache;
pub mod journal;

use chrono::{DateTime, Datelike, Days, FixedOffset, NaiveDate, NaiveTime, Utc};
use scraper::{ElementRef, Html, Selector};
use serde_json::{Value, json};
use std::{
    collections::HashSet,
    net::{IpAddr, Ipv4Addr},
};

pub const FEEDS: &[(&str, &str)] = &[
    ("hackable", "https://hackable.co.kr/project/ai-hackathon"),
    (
        "hackableContest",
        "https://hackable.co.kr/project/ai-contest",
    ),
    (
        "contestkoreaIT",
        "https://www.contestkorea.com/sub/list.php?int_gbn=1&Txt_bcode=030310001",
    ),
    (
        "contestkoreaIdea",
        "https://www.contestkorea.com/sub/list.php?int_gbn=1&Txt_bcode=031410001",
    ),
    (
        "devevent",
        "https://raw.githubusercontent.com/brave-people/Dev-Event/master/README.md",
    ),
    ("aifactory", "https://aifactory.space/ko/competition"),
    ("daker", "https://daker.ai/sitemap.xml"),
    ("wevity", "https://www.wevity.com/?c=find&s=1&gub=1&cidx=21"),
    (
        "wevityTech",
        "https://www.wevity.com/?c=find&s=1&gub=1&cidx=22",
    ),
    (
        "devpost",
        "https://devpost.com/api/hackathons?status%5B%5D=open&page=1",
    ),
    (
        "devpost2",
        "https://devpost.com/api/hackathons?status%5B%5D=open&page=2",
    ),
    ("devfolio", "https://devfolio.co/hackathons"),
    (
        "evalai",
        "https://eval.ai/api/challenges/challenge/all/all/all",
    ),
    (
        "hackclub",
        "https://hackathons.hackclub.com/api/events/upcoming/",
    ),
    ("linkareer", "https://linkareer.com/list/contest?page=1"),
    (
        "campuspick",
        "https://api2.campuspick.com/find/activity/list?target=1&limit=30&offset=0",
    ),
    (
        "thinkgood",
        "https://www.thinkcontest.com/thinkgood/user/contest/subList.do",
    ),
    (
        "allcon",
        "https://www.all-con.co.kr/page/ajax.contest_list.php",
    ),
];

pub fn parse_safe_https_parts(url: &str) -> Option<(&str, &str)> {
    if url.len() > 600
        || url
            .chars()
            .any(|c| c.is_control() || c == '\\' || c.is_whitespace())
    {
        return None;
    }
    let rest = url.strip_prefix("https://")?;
    if rest.is_empty() {
        return None;
    }
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    if authority.is_empty() || authority.contains('@') || authority.contains(':') {
        return None;
    }
    if !authority
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || b".-".contains(&c))
    {
        return None;
    }
    Some((authority, path))
}

pub fn public_link(url: &str) -> bool {
    let Some((host, path)) = parse_safe_https_parts(url) else {
        return false;
    };
    if host == "raw.githubusercontent.com" {
        return path.starts_with("brave-people/Dev-Event/");
    }
    matches!(
        host,
        "aifactory.space"
            | "www.wevity.com"
            | "daker.ai"
            | "devpost.com"
            | "yoill.com"
            | "www.bizinfo.go.kr"
            | "hackable.co.kr"
            | "www.contestkorea.com"
            | "devfolio.co"
            | "eval.ai"
            | "hackathons.hackclub.com"
            | "linkareer.com"
            | "www.linkareer.com"
            | "api2.campuspick.com"
            | "www.campuspick.com"
            | "www.thinkcontest.com"
            | "www.all-con.co.kr"
    ) || host.ends_with(".devpost.com")
        || host.ends_with(".devfolio.co")
}

pub fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_v4(v4),
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_public_v4(mapped);
            }
            let s = v6.segments();
            let is_doc = s[0] == 0x2001 && s[1] == 0x0db8;
            let is_discard = s[0] == 0x0100 && s[1] == 0 && s[2] == 0 && s[3] == 0;
            let is_ula = (s[0] & 0xfe00) == 0xfc00;
            let is_link_local = (s[0] & 0xffc0) == 0xfe80;
            !v6.is_loopback()
                && !v6.is_unspecified()
                && !v6.is_multicast()
                && !is_ula
                && !is_link_local
                && !is_doc
                && !is_discard
        }
    }
}

fn is_public_v4(v4: Ipv4Addr) -> bool {
    let o = v4.octets();
    let is_cgnat = o[0] == 100 && (o[1] & 0xc0) == 64;
    let is_benchmark = o[0] == 198 && (o[1] & 0xfe) == 18;
    let is_doc = (o[0] == 192 && o[1] == 0 && o[2] == 2)
        || (o[0] == 198 && o[1] == 51 && o[2] == 100)
        || (o[0] == 203 && o[1] == 0 && o[2] == 113);
    let is_proto_assign = o[0] == 192 && o[1] == 0 && o[2] == 0;
    !v4.is_loopback()
        && !v4.is_private()
        && !v4.is_link_local()
        && !v4.is_unspecified()
        && !v4.is_broadcast()
        && !v4.is_multicast()
        && o[0] != 0
        && o[0] < 240
        && !is_cgnat
        && !is_benchmark
        && !is_doc
        && !is_proto_assign
}

/// Dev-Event, Hack Club 등 신뢰 피드 본문에 수록된 외부 대회 주최자 HTTPS 주소를 안전하게 검증한다.
pub fn discovered_link_ok(url: &str) -> bool {
    let Some((host, _)) = parse_safe_https_parts(url) else {
        return false;
    };
    let lower = host.to_ascii_lowercase();
    if lower == "localhost"
        || lower.parse::<IpAddr>().is_ok()
        || !lower.contains('.')
        || lower.starts_with('.')
        || lower.ends_with('.')
    {
        return false;
    }
    let tld = lower.rsplit('.').next().unwrap_or("");
    if tld.len() < 2 || !tld.bytes().all(|b| b.is_ascii_alphabetic()) {
        return false;
    }
    !matches!(
        tld,
        "local"
            | "internal"
            | "invalid"
            | "test"
            | "example"
            | "arpa"
            | "localhost"
            | "onion"
            | "lan"
            | "home"
    ) && !lower.ends_with(".local")
        && !lower.ends_with(".internal")
        && !lower.ends_with(".invalid")
}

macro_rules! sel {
    ($css:literal) => {{
        static S: std::sync::OnceLock<Selector> = std::sync::OnceLock::new();
        S.get_or_init(|| Selector::parse($css).expect("고정 선택자"))
    }};
}

fn label(el: ElementRef, selector: &Selector) -> String {
    el.select(selector)
        .next()
        .map(|e| {
            e.text()
                .flat_map(str::split_whitespace)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

fn clean_text(el: ElementRef) -> String {
    el.text()
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ")
}

fn known_site(root: &str, path: &str) -> String {
    if path.starts_with("https://") {
        path.to_string()
    } else if root == "www.contestkorea.com" && path.starts_with("view.php") {
        format!("https://www.contestkorea.com/sub/{path}")
    } else {
        format!("https://{}/{}", root, path.trim_start_matches('/'))
    }
}

fn date_text(s: &str) -> Option<NaiveDate> {
    let end = s.rsplit(['–', '-']).next()?.trim();
    ["%b %d, %Y", "%B %d, %Y"]
        .iter()
        .find_map(|f| NaiveDate::parse_from_str(end, f).ok())
}

fn period_start(s: &str, end: NaiveDate) -> Option<NaiveDate> {
    let (left, _) = s.split_once(['–', '-'])?;
    let left = left.trim();
    if left.contains(',') {
        return date_text(left).filter(|d| *d <= end);
    }
    let day = if left.bytes().all(|c| c.is_ascii_digit()) {
        end.with_day(left.parse().ok()?)?
    } else {
        date_text(&format!("{left}, {}", end.year()))?
    };
    let start = if day > end {
        day.with_year(end.year() - 1)?
    } else {
        day
    };
    ((end - start).num_days() <= 180).then_some(start)
}

fn kst() -> FixedOffset {
    FixedOffset::east_opt(9 * 3600).unwrap()
}

fn parse_rfc3339_kst(s: &str) -> Option<DateTime<FixedOffset>> {
    DateTime::parse_from_rfc3339(s.trim())
        .ok()
        .map(|dt| dt.with_timezone(&kst()))
}

fn parse_mmdd(tok: &str) -> Option<(u32, u32)> {
    let mut nums = [0u32; 2];
    let mut i = 0;
    let mut cur = String::new();
    for ch in tok.chars() {
        if ch.is_ascii_digit() {
            cur.push(ch);
        } else if !cur.is_empty() {
            if i < 2 {
                nums[i] = cur.parse().ok()?;
                i += 1;
            }
            cur.clear();
            if ch == '(' || ch == '~' || ch == ':' {
                break;
            }
        }
    }
    if !cur.is_empty() && i < 2 {
        nums[i] = cur.parse().ok()?;
        i += 1;
    }
    if i == 2 && (1..=12).contains(&nums[0]) && (1..=31).contains(&nums[1]) {
        Some((nums[0], nums[1]))
    } else {
        None
    }
}

fn resolve_mmdd_near(m: u32, d: u32, hint: NaiveDate) -> Option<NaiveDate> {
    [hint.year() - 1, hint.year(), hint.year() + 1]
        .into_iter()
        .filter_map(|y| NaiveDate::from_ymd_opt(y, m, d))
        .min_by_key(|cand| (*cand - hint).num_days().abs())
}

fn resolve_mmdd_not_after(m: u32, d: u32, end: NaiveDate) -> Option<NaiveDate> {
    [end.year(), end.year() - 1]
        .into_iter()
        .filter_map(|y| NaiveDate::from_ymd_opt(y, m, d))
        .find(|cand| *cand <= end && (end - *cand).num_days() <= 365)
}

fn resolve_mmdd_not_before(m: u32, d: u32, start: NaiveDate) -> Option<NaiveDate> {
    [start.year(), start.year() + 1]
        .into_iter()
        .filter_map(|y| NaiveDate::from_ymd_opt(y, m, d))
        .find(|cand| *cand >= start && (*cand - start).num_days() <= 365)
}

fn parse_clock_token(s: &str) -> Option<NaiveTime> {
    for tok in s.split_whitespace() {
        let clean = tok.trim_end_matches(|c: char| !c.is_ascii_digit() && c != ':');
        if clean.len() == 5
            && clean.as_bytes()[2] == b':'
            && let Ok(t) = NaiveTime::parse_from_str(clean, "%H:%M")
        {
            return Some(t);
        }
    }
    None
}

fn ai_due(raw: &str, id: &str) -> Option<DateTime<FixedOffset>> {
    let head = format!("\"id\":\"{id}\",\"type\":");
    for rest in raw.split(&head).skip(1) {
        let Some((entry, _)) = rest.split_once('}') else {
            continue;
        };
        if let Some((_, d)) = entry.split_once("\"participationDeadline\":\"")
            && let Ok(ts) = DateTime::parse_from_rfc3339(d.split('"').next()?)
        {
            return Some(ts.with_timezone(&kst()));
        }
    }
    None
}

fn is_corporate_promo_noise(title: &str) -> bool {
    let lower = title.to_lowercase();
    let keep_event = lower.contains("해커톤")
        || lower.contains("경진대회")
        || lower.contains("hackathon")
        || lower.contains("데이터톤")
        || lower.contains("datathon")
        || lower.contains("챌린지")
        || lower.contains("challenge")
        || lower.contains("아이디어톤")
        || lower.contains("공모전");
    if lower.contains("소상공인 경영안정")
        || lower.contains("제조기반기업 공정자동화")
        || lower.contains("기업바우처")
        || lower.contains("방송 참여기업 모집")
        || ((lower.contains("kt알파")
            || lower.contains("참여기업 모집")
            || lower.contains("지원사업 공고"))
            && !keep_event)
    {
        return true;
    }
    !keep_event
        && (lower.contains("서포터즈")
            || lower.contains("체험단")
            || lower.contains("홍보단")
            || lower.contains("수강생")
            || lower.contains("채용설명회")
            || lower.contains("유료 강의")
            || lower.contains("팔로우 이벤트")
            || lower.contains("소문내기")
            || lower.contains("좋아요 이벤트")
            || lower.contains("방청 이벤트")
            || lower.contains("댓글 이벤트")
            || lower.contains("sns 이벤트"))
}

fn classify_category(key: &str, title: &str, info: &str) -> &'static str {
    let t = title.to_lowercase();
    let full = format!("{title} {info}").to_lowercase();
    if key == "evalai"
        || t.contains("논문")
        || t.contains("학술")
        || t.contains("심포지엄")
        || t.contains("연구계획서")
        || t.contains("콜로키움")
        || t.contains("paper")
        || t.contains("cvpr")
        || t.contains("iccv")
        || t.contains("neurips")
        || t.contains("icml")
        || full.contains("research challenge")
    {
        return "paper";
    }
    if key == "daker"
        || key == "devfolio"
        || key == "hackclub"
        || t.contains("해커톤")
        || t.contains("hackathon")
        || t.contains("게임잼")
        || t.contains("game jam")
        || t.contains("데이터톤")
        || t.contains("datathon")
        || t.contains("아이디어톤")
        || t.contains("ideathon")
        || t.contains("buildathon")
    {
        return "hackathon";
    }
    if t.contains("영상")
        || t.contains("숏폼")
        || t.contains("필름")
        || t.contains("포스터")
        || t.contains("디자인")
        || t.contains("릴스")
        || t.contains("작품 제출")
        || t.contains("시제품")
        || t.contains("노래")
    {
        return "submission";
    }
    if matches!(key, "devpost" | "devpost2") {
        return if full.contains("hack") || full.contains("challenge") || full.contains("build") {
            "hackathon"
        } else {
            "global"
        };
    }
    "contest"
}

fn infer_attendance(key: &str, text: &str) -> (&'static str, String) {
    let lower = text.to_lowercase();
    let mentions_online =
        lower.contains("온라인") || lower.contains("online") || lower.contains("virtual");
    let mentions_onsite = lower.contains("오프라인")
        || lower.contains("현장")
        || lower.contains("in-person")
        || lower.contains("offline");
    if mentions_online && mentions_onsite {
        return ("hybrid", String::new());
    }
    if mentions_onsite {
        return ("onsite", String::new());
    }
    if mentions_online || matches!(key, "aifactory" | "daker" | "evalai") {
        return ("remote", String::new());
    }
    ("unknown", String::new())
}

#[derive(Default)]
struct ExtraMeta {
    category: Option<&'static str>,
    attendance: Option<&'static str>,
    place: String,
    eligibility: String,
    announcement: String,
    judging: String,
    global: Option<bool>,
    deadline_kind: Option<&'static str>,
}

fn parse_yy_mm_dd(s: &str) -> Option<NaiveDate> {
    let clean = s.trim().trim_matches('.');
    let mut parts = clean.split(['.', '-', '/']).filter(|p| !p.is_empty());
    let y_raw: i32 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    let d: u32 = parts.next()?.parse().ok()?;
    let year = if y_raw < 100 { 2000 + y_raw } else { y_raw };
    NaiveDate::from_ymd_opt(year, m, d)
}

fn collect_linkareer_activities<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(map) => {
            if map.get("__typename").and_then(|x| x.as_str()) == Some("Activity")
                && map.get("title").and_then(|x| x.as_str()).is_some()
            {
                out.push(v);
            }
            for val in map.values() {
                collect_linkareer_activities(val, out);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                collect_linkareer_activities(item, out);
            }
        }
        _ => {}
    }
}

fn parse_thinkgood_dt(s: &str) -> (Option<NaiveDate>, Option<NaiveTime>) {
    let trimmed = s.trim();
    let date = trimmed.get(..10).and_then(|d| d.parse::<NaiveDate>().ok());
    let time = trimmed.get(11..16).and_then(|hm| {
        (hm != "00:00")
            .then(|| NaiveTime::parse_from_str(hm, "%H:%M").ok())
            .flatten()
    });
    (date, time)
}

pub fn parse(key: &str, raw: &str, now: DateTime<Utc>) -> Result<Vec<Value>, String> {
    let local = now.with_timezone(&kst());
    let today = local.date_naive();
    let mut seen = HashSet::new();
    let mut out = vec![];
    let mut recognized = false;
    let is_discovered_src = matches!(key, "devevent" | "hackclub");
    let is_global_src = matches!(
        key,
        "devpost" | "devpost2" | "devfolio" | "evalai" | "hackclub"
    );

    let mut add_meta = |title: &str,
                        link: String,
                        start: Option<NaiveDate>,
                        day: Option<NaiveDate>,
                        clock: Option<NaiveTime>,
                        info: String,
                        basis: &str,
                        meta: ExtraMeta| {
        let title = title.trim();
        let link_valid = if is_discovered_src {
            public_link(&link) || discovered_link_ok(&link)
        } else {
            public_link(&link)
        };
        if title.is_empty()
            || title.len() > 700
            || !link_valid
            || is_corporate_promo_noise(title)
            || day
                .is_some_and(|d| d < today || d == today && clock.is_some_and(|c| c < local.time()))
            || !seen.insert(link.clone())
        {
            return;
        }
        let deadline_kind = meta.deadline_kind.unwrap_or(match (key, day, clock) {
            ("aifactory", Some(_), Some(_)) => "registration",
            (_, None, _) => "unknown",
            _ => "listing",
        });
        let category = meta
            .category
            .unwrap_or_else(|| classify_category(key, title, &info));
        let (fallback_att, fallback_place) = infer_attendance(key, &format!("{title} {info}"));
        let attendance = meta.attendance.unwrap_or(fallback_att);
        let place = if meta.place.is_empty() {
            fallback_place
        } else {
            meta.place
        };
        let mut obj = json!({
            "title": title,
            "link": link,
            "startDate": start.filter(|d| day.is_some_and(|end| *d <= end)).map(|d| d.to_string()),
            "date": day.map(|d| d.to_string()).unwrap_or_default(),
            "time": clock.map(|c| c.format("%H:%M").to_string()).unwrap_or_default(),
            "info": info.chars().take(180).collect::<String>(),
            "basis": basis,
            "deadlineKind": deadline_kind,
            "category": category,
            "attendance": attendance,
            "global": meta.global.unwrap_or(is_global_src),
        });
        if !place.is_empty() {
            obj["place"] = json!(place);
        }
        if !meta.eligibility.is_empty() {
            obj["eligibility"] = json!(meta.eligibility.chars().take(80).collect::<String>());
        }
        if !meta.announcement.is_empty() {
            obj["announcement"] = json!(meta.announcement);
        }
        if !meta.judging.is_empty() {
            obj["judging"] = json!(meta.judging);
        }
        out.push(obj);
    };

    let mut add = |title: &str,
                   link: String,
                   start: Option<NaiveDate>,
                   day: Option<NaiveDate>,
                   clock: Option<NaiveTime>,
                   info: String,
                   basis: &str| {
        add_meta(
            title,
            link,
            start,
            day,
            clock,
            info,
            basis,
            ExtraMeta::default(),
        );
    };

    match key {
        "hackable" | "hackableContest" => {
            let page = Html::parse_document(raw);
            for li in page.select(sel!("li")) {
                let Some(a) = li
                    .select(sel!(
                        "a[href^='/project/ai-hackathon/'], a[href^='/project/ai-contest/']"
                    ))
                    .next()
                else {
                    continue;
                };
                let href = a.attr("href").unwrap_or("");
                let rest = href
                    .strip_prefix("/project/ai-hackathon/")
                    .or_else(|| href.strip_prefix("/project/ai-contest/"))
                    .unwrap_or("");
                if rest.is_empty()
                    || rest.contains('/')
                    || !rest.chars().next().is_some_and(|c| c.is_ascii_digit())
                {
                    continue;
                }
                recognized = true;
                let title = clean_text(a);
                let li_text = clean_text(li);
                let mut d_day: Option<NaiveDate> = None;
                let mut prize = String::new();
                let words: Vec<&str> = li_text.split_whitespace().collect();
                for (idx, w) in words.iter().enumerate() {
                    if *w == "D-Day" || *w == "오늘마감" {
                        d_day = Some(today);
                    } else if let Some(n) = w.strip_prefix("D-").and_then(|s| s.parse::<u64>().ok())
                        && n <= 730
                    {
                        d_day = today.checked_add_days(Days::new(n));
                    } else if *w == "시상규모"
                        && let Some(next) = words.get(idx + 1)
                        && *next != "미정"
                    {
                        prize = format!("시상 {next}");
                    }
                }
                if title.is_empty() {
                    continue;
                }
                let mut elig = String::new();
                if title.contains("대학생") || title.contains("대학(원)생") {
                    elig = "대학생 · 대학(원)생".into();
                }
                let info = if prize.is_empty() {
                    "해커블 AI 공모".into()
                } else {
                    format!("해커블 · {prize}")
                };
                add_meta(
                    &title,
                    known_site("hackable.co.kr", href),
                    None,
                    d_day,
                    None,
                    info,
                    "해커블 남은 일수 · 원문 상세 확인",
                    ExtraMeta {
                        category: Some(classify_category(key, &title, "")),
                        eligibility: elig,
                        ..Default::default()
                    },
                );
            }
        }
        "contestkoreaIT" | "contestkoreaIdea" => {
            let page = Html::parse_document(raw);
            for li in page.select(sel!("div.list_style_2 > ul > li")) {
                let Some(a) = li.select(sel!("div.title a[href*='view.php']")).next() else {
                    continue;
                };
                let Some(href) = a.attr("href").filter(|h| h.contains("str_no=")) else {
                    continue;
                };
                recognized = true;
                let cond = label(li, sel!("div.d-day span.condition"));
                if cond.contains("마감") && !cond.contains("마감임박") || cond.contains("종료")
                {
                    continue;
                }
                let day_badge = label(li, sel!("div.d-day span.day"));
                let d_offset =
                    if day_badge.starts_with("D-Day") || day_badge.starts_with("오늘마감") {
                        Some(0u64)
                    } else {
                        day_badge
                            .strip_prefix("D-")
                            .and_then(|s| s.split_whitespace().next()?.parse::<u64>().ok())
                            .filter(|n| *n <= 730)
                    };
                let hint_end = d_offset
                    .and_then(|n| today.checked_add_days(Days::new(n)))
                    .unwrap_or(today);
                let title_raw = label(li, sel!("div.title a span.txt"));
                let title = if title_raw.is_empty() {
                    clean_text(a)
                } else {
                    title_raw
                };
                let cat_label = label(li, sel!("div.title a span.category"));
                let host = label(li, sel!("ul.host li.icon_1"))
                    .trim_start_matches("주최")
                    .trim_start_matches([' ', '.'])
                    .trim()
                    .to_string();
                let target_raw = label(li, sel!("ul.host li.icon_2"));
                let target = target_raw
                    .trim_start_matches("대상")
                    .trim_start_matches([' ', '.'])
                    .trim_end_matches('▶')
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && !s.starts_with("해당자"))
                    .collect::<Vec<_>>()
                    .join(" · ");

                let step1 = label(li, sel!("span.step-1"))
                    .trim_start_matches("접수")
                    .trim()
                    .to_string();
                let step2 = label(li, sel!("span.step-2"))
                    .trim_start_matches("심사")
                    .trim()
                    .to_string();
                let step3 = label(li, sel!("span.step-3"))
                    .trim_start_matches("발표")
                    .trim()
                    .to_string();

                let (start_d, end_d) = if let Some((l, r)) = step1.split_once('~') {
                    let ed = parse_mmdd(r)
                        .and_then(|(m, d)| resolve_mmdd_near(m, d, hint_end))
                        .or_else(|| d_offset.and_then(|n| today.checked_add_days(Days::new(n))));
                    let sd = ed.and_then(|e| {
                        parse_mmdd(l).and_then(|(m, d)| resolve_mmdd_not_after(m, d, e))
                    });
                    (sd, ed)
                } else {
                    let ed = parse_mmdd(&step1)
                        .and_then(|(m, d)| resolve_mmdd_near(m, d, hint_end))
                        .or_else(|| d_offset.and_then(|n| today.checked_add_days(Days::new(n))));
                    (None, ed)
                };

                let ann = if let Some(ed) = end_d {
                    let ann_part = step3.rsplit('~').next().unwrap_or(&step3);
                    parse_mmdd(ann_part)
                        .and_then(|(m, d)| resolve_mmdd_not_before(m, d, ed))
                        .map(|d| d.to_string())
                        .unwrap_or_default()
                } else {
                    String::new()
                };

                let info_parts: Vec<String> = [
                    (!cat_label.is_empty()).then_some(cat_label),
                    (!host.is_empty()).then_some(host),
                    (!target.is_empty()).then(|| format!("대상 {target}")),
                    (!step2.is_empty()).then(|| format!("심사 {step2}")),
                ]
                .into_iter()
                .flatten()
                .collect();

                add_meta(
                    &title,
                    known_site("www.contestkorea.com", href),
                    start_d,
                    end_d,
                    None,
                    info_parts.join(" · "),
                    "접수·심사·발표 일정 기준",
                    ExtraMeta {
                        eligibility: target,
                        announcement: ann,
                        judging: step2,
                        ..Default::default()
                    },
                );
            }
        }
        "devevent" => {
            let mut sec_year = today.year();
            let mut sec_month = today.month();
            let lines: Vec<&str> = raw.lines().collect();
            let mut i = 0;
            while i < lines.len() {
                let line = lines[i].trim();
                if let Some(rest) = line.strip_prefix("## ") {
                    let clean = rest.trim_matches('`');
                    if let Some((y_part, m_part)) = clean.split_once("년") {
                        let y_digits: String =
                            y_part.chars().filter(|c| c.is_ascii_digit()).collect();
                        let m_digits: String =
                            m_part.chars().filter(|c| c.is_ascii_digit()).collect();
                        if let (Ok(yy), Ok(mm)) = (y_digits.parse::<i32>(), m_digits.parse::<u32>())
                            && (1..=12).contains(&mm)
                        {
                            sec_year = if yy < 100 { 2000 + yy } else { yy };
                            sec_month = mm;
                            recognized = true;
                        }
                    }
                    i += 1;
                    continue;
                }
                if let Some(after_head) = line.strip_prefix("- __[")
                    && let Some((title, link_rest)) = after_head.split_once("](")
                    && let Some((url, _)) = link_rest.split_once(')')
                {
                    recognized = true;
                    let mut tags = Vec::new();
                    let mut host_org = String::new();
                    let mut reg_line = String::new();
                    let mut date_line = String::new();
                    let mut j = i + 1;
                    while j < lines.len() {
                        let sub = lines[j];
                        if sub.starts_with("- ") || sub.starts_with("## ") || sub.trim().is_empty()
                        {
                            break;
                        }
                        let st = sub.trim();
                        if let Some(rest) = st.strip_prefix("- 분류:") {
                            for seg in rest.split('`').skip(1).step_by(2) {
                                tags.push(seg.trim().to_string());
                            }
                        } else if let Some(rest) = st.strip_prefix("- 주최:") {
                            host_org = rest.trim().to_string();
                        } else if let Some(rest) = st
                            .strip_prefix("- 접수:")
                            .or_else(|| st.strip_prefix("- 신청:"))
                        {
                            reg_line = rest.trim().to_string();
                        } else if let Some(rest) = st.strip_prefix("- 일시:") {
                            date_line = rest.trim().to_string();
                        }
                        j += 1;
                    }
                    i = j;

                    let title_lower = title.to_lowercase();
                    let is_contest_tag = tags.iter().any(|t| t == "대회")
                        || title_lower.contains("해커톤")
                        || title_lower.contains("경진대회")
                        || title_lower.contains("데이터톤")
                        || title_lower.contains("아이디어톤")
                        || title_lower.contains("챌린지")
                        || title_lower.contains("공모전")
                        || title_lower.contains("hackathon")
                        || title_lower.contains("challenge");
                    if !is_contest_tag {
                        continue;
                    }

                    let mut has_online = false;
                    let mut has_onsite = false;
                    let mut place = String::new();
                    for t in &tags {
                        if t == "온라인" {
                            has_online = true;
                        } else if t.starts_with("오프라인") {
                            has_onsite = true;
                            if let Some((_, inner)) = t.split_once('(') {
                                place = inner.trim_end_matches(')').trim().to_string();
                            }
                        }
                    }
                    let attendance = match (has_online, has_onsite) {
                        (true, true) => Some("hybrid"),
                        (false, true) => Some("onsite"),
                        (true, false) => Some("remote"),
                        (false, false) => None,
                    };

                    let has_reg = !reg_line.is_empty();
                    let span_raw = if has_reg { &reg_line } else { &date_line };
                    let hint = NaiveDate::from_ymd_opt(sec_year, sec_month, 15).unwrap_or(today);
                    let (start_d, end_d, end_clock) = if let Some((l, r)) = span_raw.split_once('~')
                    {
                        let ed = parse_mmdd(r).and_then(|(m, d)| resolve_mmdd_near(m, d, hint));
                        let sd = ed.and_then(|e| {
                            parse_mmdd(l).and_then(|(m, d)| resolve_mmdd_not_after(m, d, e))
                        });
                        (sd, ed, parse_clock_token(r))
                    } else {
                        let ed =
                            parse_mmdd(span_raw).and_then(|(m, d)| resolve_mmdd_near(m, d, hint));
                        (None, ed, parse_clock_token(span_raw))
                    };

                    let mut info_parts = Vec::new();
                    if !host_org.is_empty() {
                        info_parts.push(host_org);
                    }
                    if !place.is_empty() {
                        info_parts.push(format!("오프라인 {place}"));
                    }
                    for t in &tags {
                        if t != "무료" && t != "유료" && t != "대회" && !info_parts.contains(t)
                        {
                            info_parts.push(t.clone());
                        }
                    }
                    add_meta(
                        title.trim(),
                        url.trim().to_string(),
                        start_d,
                        end_d,
                        end_clock,
                        info_parts.join(" · "),
                        if has_reg {
                            "Dev-Event 접수 기간 기준"
                        } else {
                            "Dev-Event 일정 기준"
                        },
                        ExtraMeta {
                            attendance,
                            place,
                            deadline_kind: if has_reg && end_d.is_some() && end_clock.is_some() {
                                Some("registration")
                            } else {
                                None
                            },
                            ..Default::default()
                        },
                    );
                    continue;
                }
                i += 1;
            }
        }
        "devfolio" => {
            let doc = Html::parse_document(raw);
            let Some(el) = doc.select(sel!("script#__NEXT_DATA__")).next() else {
                return Err("Devfolio 데이터 영역을 찾지 못했습니다".into());
            };
            let body: String = el.text().collect();
            let data: Value =
                serde_json::from_str(body.trim()).map_err(|_| "Devfolio 목록을 읽지 못했습니다")?;
            let open_list = data["props"]["pageProps"]["dehydratedState"]["queries"]
                .as_array()
                .and_then(|qs| {
                    qs.iter()
                        .find_map(|q| q["state"]["data"]["open_hackathons"].as_array())
                })
                .or_else(|| data["props"]["pageProps"]["open_hackathons"].as_array())
                .ok_or("Devfolio 해커톤 배열이 없습니다")?;
            recognized = open_list.is_empty();
            for item in open_list {
                recognized = true;
                let title = item["name"].as_str().unwrap_or("");
                let slug = item["slug"].as_str().unwrap_or("");
                if slug.is_empty()
                    || !slug
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                {
                    continue;
                }
                let start_ts = item["settings"]["reg_starts_at"]
                    .as_str()
                    .or_else(|| item["starts_at"].as_str())
                    .and_then(parse_rfc3339_kst);
                let end_ts = item["ends_at"]
                    .as_str()
                    .or_else(|| item["settings"]["reg_ends_at"].as_str())
                    .and_then(parse_rfc3339_kst);
                let is_online = item["is_online"].as_bool().unwrap_or(false);
                let city = item["city"].as_str().unwrap_or("").trim();
                let country = item["country"].as_str().unwrap_or("").trim();
                let place = match (city.is_empty(), country.is_empty()) {
                    (false, false) => format!("{city}, {country}"),
                    (false, true) => city.to_string(),
                    (true, false) => country.to_string(),
                    (true, true) => String::new(),
                };
                let mut parts = Vec::new();
                if let Some(themes) = item["themes"].as_array() {
                    for th in themes {
                        if let Some(n) = th["theme"]["name"].as_str() {
                            parts.push(n.to_string());
                        }
                    }
                }
                if !place.is_empty() {
                    parts.push(place.clone());
                } else if is_online {
                    parts.push("Online Global".into());
                }
                let students_only = item["settings"]["students_only"].as_bool().unwrap_or(false);
                add_meta(
                    title,
                    format!("https://{slug}.devfolio.co/"),
                    start_ts.map(|t| t.date_naive()),
                    end_ts.map(|t| t.date_naive()),
                    end_ts.map(|t| t.time()),
                    parts.join(" · "),
                    "Devfolio 한국 시간 환산 마감",
                    ExtraMeta {
                        category: Some("hackathon"),
                        attendance: Some(if is_online { "remote" } else { "onsite" }),
                        place,
                        eligibility: if students_only {
                            "학생 대상".into()
                        } else {
                            String::new()
                        },
                        global: Some(true),
                        deadline_kind: if end_ts.is_some() {
                            Some("official")
                        } else {
                            None
                        },
                        ..Default::default()
                    },
                );
            }
        }
        "evalai" => {
            let data: Value =
                serde_json::from_str(raw).map_err(|_| "EvalAI 응답을 읽지 못했습니다")?;
            let results = data["results"]
                .as_array()
                .ok_or("EvalAI 챌린지 목록이 없습니다")?;
            recognized = results.is_empty();
            for c in results {
                recognized = true;
                if c["is_active"] != true {
                    continue;
                }
                let Some(id) = c["id"].as_u64() else {
                    continue;
                };
                let title = c["title"].as_str().unwrap_or("");
                let start_ts = c["start_date"].as_str().and_then(parse_rfc3339_kst);
                let end_ts = c["end_date"].as_str().and_then(parse_rfc3339_kst);
                let (day, clock, basis) = match end_ts {
                    Some(ts) if ts.year() >= 2035 => (None, None, "상시 학술 벤치마크 · 원문 확인"),
                    Some(ts) => (
                        Some(ts.date_naive()),
                        Some(ts.time()),
                        "EvalAI 한국 시간 환산 마감",
                    ),
                    None => (None, None, "EvalAI 일정 확인"),
                };
                let mut tags = c["list_tags"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|t| t.as_str())
                    .take(4)
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>();
                if let Some(desc) = c["short_description"].as_str()
                    && !desc.trim().is_empty()
                {
                    tags.push(desc.trim().to_string());
                }
                add_meta(
                    title,
                    format!("https://eval.ai/web/challenges/challenge-page/{id}/overview"),
                    start_ts.map(|t| t.date_naive()),
                    day,
                    clock,
                    tags.join(" · "),
                    basis,
                    ExtraMeta {
                        category: Some("paper"),
                        attendance: Some("remote"),
                        global: Some(true),
                        deadline_kind: if day.is_some() {
                            Some("official")
                        } else {
                            None
                        },
                        ..Default::default()
                    },
                );
            }
        }
        "hackclub" => {
            let arr: Vec<Value> =
                serde_json::from_str(raw).map_err(|_| "Hack Club 목록을 읽지 못했습니다")?;
            recognized = true;
            for item in arr {
                let title = item["name"].as_str().unwrap_or("");
                let link = item["website"].as_str().unwrap_or("").to_string();
                let start_ts = item["start"].as_str().and_then(parse_rfc3339_kst);
                let end_ts = item["end"].as_str().and_then(parse_rfc3339_kst);
                let is_virtual = item["virtual"].as_bool().unwrap_or(false);
                let is_hybrid = item["hybrid"].as_bool().unwrap_or(false);
                let attendance = if is_hybrid {
                    "hybrid"
                } else if is_virtual {
                    "remote"
                } else {
                    "onsite"
                };
                let city = item["city"].as_str().unwrap_or("").trim();
                let country = item["country"].as_str().unwrap_or("").trim();
                let place = match (city.is_empty(), country.is_empty()) {
                    (false, false) => format!("{city}, {country}"),
                    (false, true) => city.to_string(),
                    (true, false) => country.to_string(),
                    (true, true) => String::new(),
                };
                let info = if !place.is_empty() {
                    format!("학생 해커톤 · {place}")
                } else if attendance == "onsite" {
                    "학생 해커톤 · 오프라인(장소 공고 확인)".into()
                } else if attendance == "hybrid" {
                    "학생 해커톤 · 온·오프라인".into()
                } else {
                    "학생 해커톤 · Online".into()
                };
                add_meta(
                    title,
                    link,
                    start_ts.map(|t| t.date_naive()),
                    end_ts.map(|t| t.date_naive()),
                    end_ts.map(|t| t.time()),
                    info,
                    "Hack Club 글로벌 행사 일정",
                    ExtraMeta {
                        category: Some("hackathon"),
                        attendance: Some(attendance),
                        place,
                        eligibility: "학생 대상 · 글로벌".into(),
                        global: Some(true),
                        deadline_kind: if end_ts.is_some() {
                            Some("listing")
                        } else {
                            None
                        },
                        ..Default::default()
                    },
                );
            }
        }
        "bizinfo" => {
            let html = Html::parse_document(raw);
            for row in html.select(sel!("tbody tr")) {
                let Some(a) = row.select(sel!("a[href*='selectSIIA200Detail.do']")).next() else {
                    continue;
                };
                let Some(url) = a
                    .attr("href")
                    .filter(|s| s.starts_with("/sii/siia/") && s.contains("pblancId=PBLN_"))
                else {
                    continue;
                };
                let fields: Vec<_> = row
                    .select(sel!("td"))
                    .map(|x| x.text().collect::<String>().trim().to_owned())
                    .collect();
                if fields.len() < 5 {
                    continue;
                }
                recognized = true;
                let deadline = fields[3]
                    .rsplit('~')
                    .next()
                    .and_then(|end| end.trim().parse::<NaiveDate>().ok());
                let title = label(row, sel!("a[href*='selectSIIA200Detail.do']"));
                let link = known_site("www.bizinfo.go.kr", url);
                add(
                    &title,
                    link,
                    fields[3]
                        .split_once('~')
                        .and_then(|(v, _)| v.trim().parse::<NaiveDate>().ok()),
                    deadline,
                    None,
                    format!(
                        "정책 지원사업 · {} · {} · {}",
                        fields[1], fields[4], fields[3]
                    ),
                    "신청 기간 · 지역 및 사업자 자격 확인",
                );
            }
        }
        "devpost" | "devpost2" => {
            let data: Value =
                serde_json::from_str(raw).map_err(|_| "목록 응답을 읽지 못했습니다")?;
            let arr = data["hackathons"]
                .as_array()
                .ok_or("대회 목록이 없습니다")?;
            recognized = arr.is_empty();
            for item in arr {
                if item["open_state"] != "open" || item["invite_only"] == true {
                    recognized = true;
                    continue;
                }
                let Some(d) = date_text(item["submission_period_dates"].as_str().unwrap_or(""))
                else {
                    continue;
                };
                recognized = true;
                let loc_icon = item["displayed_location"]["icon"]
                    .as_str()
                    .unwrap_or("globe");
                let loc_name = item["displayed_location"]["location"]
                    .as_str()
                    .unwrap_or("")
                    .trim();
                let is_remote = loc_icon == "globe"
                    || loc_name.eq_ignore_ascii_case("online")
                    || loc_name.is_empty();
                let mut info_parts = item["themes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v["name"].as_str().map(|s| s.to_string()))
                    .collect::<Vec<_>>();
                if !is_remote && !loc_name.is_empty() {
                    info_parts.push(format!("In-person: {loc_name}"));
                }
                let title = item["title"].as_str().unwrap_or("");
                let info = info_parts.join(" · ");
                add_meta(
                    title,
                    item["url"].as_str().unwrap_or("").to_string(),
                    period_start(item["submission_period_dates"].as_str().unwrap_or(""), d),
                    Some(d),
                    None,
                    info,
                    "현지 마감일 · 시차 확인",
                    ExtraMeta {
                        category: Some("hackathon"),
                        attendance: Some(if is_remote { "remote" } else { "onsite" }),
                        place: if is_remote {
                            String::new()
                        } else {
                            loc_name.to_string()
                        },
                        global: Some(true),
                        ..Default::default()
                    },
                );
            }
        }
        "daker" => {
            let old = include_str!("기존_데이커.txt");
            let base = "https://daker.ai/public/hackathons/";
            for l in raw
                .split("<loc>")
                .skip(1)
                .filter_map(|s| s.split_once("</loc>"))
                .filter_map(|(s, _)| s.trim().strip_prefix(base))
            {
                if l.is_empty()
                    || l.contains('/')
                    || !l
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
                {
                    continue;
                }
                recognized = true;
                if !old.lines().any(|s| s.trim() == l) {
                    add_meta(
                        &l.replace(['-', '_'], " "),
                        format!("{base}{l}"),
                        None,
                        None,
                        None,
                        "데이콘 · 데이커 새 해커톤".into(),
                        "접수 여부·일정 확인",
                        ExtraMeta {
                            category: Some("hackathon"),
                            attendance: Some("remote"),
                            ..Default::default()
                        },
                    )
                }
            }
        }
        "yoill" => {
            let page = Html::parse_document(raw);
            for e in page.select(sel!("a.yt-poster-link, a.yq-latest-link")) {
                let Some(t) = e.select(sel!("time[datetime]")).next() else {
                    continue;
                };
                let Ok(d) = t.attr("datetime").unwrap_or("").parse::<NaiveDate>() else {
                    continue;
                };
                recognized = true;
                let txt = label(e, sel!("time"));
                if !txt.contains("마감") || label(e, sel!(".yt-card-state")).contains("종료") {
                    continue;
                }
                let tm = txt
                    .split_whitespace()
                    .find_map(|s| NaiveTime::parse_from_str(s, "%H:%M").ok());
                let title = label(e, sel!("h3"));
                add(
                    title.split('|').next().unwrap_or(""),
                    known_site("yoill.com", e.attr("href").unwrap_or("")),
                    None,
                    Some(d),
                    tm,
                    label(e, sel!(".yt-card-field,.yq-latest-field"))
                        + " · "
                        + &label(e, sel!(".yt-card-host,.yq-latest-host")),
                    "모집 목록 기준",
                );
            }
        }
        "wevity" | "wevityIT" | "wevityIdea" | "wevityTech" => {
            let page = Html::parse_document(raw);
            for e in page.select(sel!(".ms-list .list li")) {
                let Some(a) = e.select(sel!(".tit a")).next() else {
                    continue;
                };
                let status = label(e, sel!(".day"));
                if status.contains("접수마감") || status.contains("종료") {
                    recognized = true;
                    continue;
                }
                let head = status.split_whitespace().next().unwrap_or("");
                let offset = if head.starts_with("D-Day") || head.starts_with("오늘마감") {
                    0
                } else if let Some(n) = head.strip_prefix("D-").and_then(|s| {
                    s.trim_end_matches(|c: char| !c.is_ascii_digit())
                        .parse::<u64>()
                        .ok()
                }) {
                    n
                } else {
                    continue;
                };
                if offset > 730 {
                    continue;
                }
                recognized = true;
                let Some(href) = a.attr("href").filter(|v| v.contains("ix=")) else {
                    continue;
                };
                let title = a.text().next().unwrap_or("");
                let sub = label(e, sel!(".sub-tit"));
                let elig = if format!("{title} {sub}").contains("대학생") {
                    "대학생 · 일반".into()
                } else {
                    String::new()
                };
                add_meta(
                    title,
                    known_site("www.wevity.com", href),
                    None,
                    today.checked_add_days(Days::new(offset)),
                    None,
                    label(e, sel!(".organ")) + " · " + &sub,
                    "남은 일수로 계산 · 시각 확인",
                    ExtraMeta {
                        eligibility: elig,
                        ..Default::default()
                    },
                );
            }
        }
        "aifactory" => {
            let page = Html::parse_document(raw);
            let normalized = raw.replace("\\\"", "\"");
            let mut active = 0;
            let mut usable = 0;
            for e in page.select(sel!("a[href^='/ko/competitions/']")) {
                let href = e.attr("href").unwrap_or("");
                let info = e.text().collect::<String>();
                recognized = true;
                if !info.contains("접수중")
                    || info.contains("조기 종료")
                    || info.contains("마감으로")
                {
                    continue;
                }
                active += 1;
                let Some(ts) = ai_due(&normalized, href.rsplit('/').next().unwrap_or("")) else {
                    continue;
                };
                let title = label(e, sel!("p.line-clamp-2"));
                if title.is_empty() {
                    continue;
                }
                usable += 1;
                add_meta(
                    &title,
                    known_site("aifactory.space", href),
                    None,
                    Some(ts.date_naive()),
                    Some(ts.time()),
                    label(e, sel!("p.line-clamp-1")),
                    "참가 접수 마감",
                    ExtraMeta {
                        category: Some(classify_category("aifactory", &title, "")),
                        attendance: Some("remote"),
                        ..Default::default()
                    },
                );
            }
            if active > 0 && usable == 0 {
                return Err("참가 마감일을 확인하지 못했습니다".into());
            }
        }
        "linkareer" => {
            let doc = Html::parse_document(raw);
            let Some(el) = doc.select(sel!("script#__NEXT_DATA__")).next() else {
                return Err("링커리어 데이터 영역을 찾지 못했습니다".into());
            };
            let body: String = el.text().collect();
            let data: Value =
                serde_json::from_str(body.trim()).map_err(|_| "링커리어 목록을 읽지 못했습니다")?;
            let mut acts = Vec::new();
            collect_linkareer_activities(&data, &mut acts);
            recognized = !acts.is_empty() || body.contains("Activity");
            for act in acts {
                let id_str = act["id"]
                    .as_str()
                    .map(|s| s.to_string())
                    .or_else(|| act["id"].as_u64().map(|n| n.to_string()))
                    .unwrap_or_default();
                if id_str.is_empty() || !id_str.bytes().all(|b| b.is_ascii_alphanumeric()) {
                    continue;
                }
                let title = act["title"].as_str().unwrap_or("").trim();
                let org = act["organizationName"].as_str().unwrap_or("").trim();
                let close_ms = act["recruitCloseAt"].as_i64();
                let end_ts = close_ms.and_then(|ms| {
                    DateTime::from_timestamp_millis(ms).map(|dt| dt.with_timezone(&kst()))
                });
                let start_ts = act["recruitStartAt"].as_i64().and_then(|ms| {
                    DateTime::from_timestamp_millis(ms).map(|dt| dt.with_timezone(&kst()))
                });
                let info = if org.is_empty() {
                    "링커리어 공모전 · 대외활동".into()
                } else {
                    format!("링커리어 · {org}")
                };
                let elig = if title.contains("대학생") || title.contains("대학원생") {
                    "대학생 · 대학(원)생".into()
                } else {
                    "대학생 · 일반".into()
                };
                add_meta(
                    title,
                    format!("https://linkareer.com/activity/{id_str}"),
                    start_ts.map(|t| t.date_naive()),
                    end_ts.map(|t| t.date_naive()),
                    end_ts.map(|t| t.time()),
                    info,
                    "링커리어 모집 마감 기준",
                    ExtraMeta {
                        eligibility: elig,
                        deadline_kind: if end_ts.is_some() {
                            Some("registration")
                        } else {
                            None
                        },
                        ..Default::default()
                    },
                );
            }
        }
        "campuspick" => {
            let data: Value =
                serde_json::from_str(raw).map_err(|_| "캠퍼스픽 응답을 읽지 못했습니다")?;
            let arr = data["result"]["activities"]
                .as_array()
                .ok_or("캠퍼스픽 목록이 없습니다")?;
            recognized = true;
            for item in arr {
                let Some(id) = item["id"].as_u64() else {
                    continue;
                };
                let title = item["title"].as_str().unwrap_or("").trim();
                let end_d = item["endDate"]
                    .as_str()
                    .and_then(|d| d.trim().parse::<NaiveDate>().ok());
                let company = item["company"].as_str().unwrap_or("").trim();
                let region_raw = item["region"].as_str().unwrap_or("").trim();
                let place = if region_raw.is_empty() || region_raw.eq_ignore_ascii_case("null") {
                    String::new()
                } else {
                    region_raw.to_string()
                };
                let mut info_parts = Vec::new();
                if !company.is_empty() {
                    info_parts.push(company.to_string());
                }
                if !place.is_empty() {
                    info_parts.push(place.clone());
                }
                let info = if info_parts.is_empty() {
                    "캠퍼스픽 대학생 공모전".into()
                } else {
                    format!("캠퍼스픽 · {}", info_parts.join(" · "))
                };
                let elig = if title.contains("누구나") || title.contains("일반인") {
                    "대학생 · 일반".into()
                } else {
                    "대학생 · 20대".into()
                };
                let att = if !place.is_empty() {
                    Some("onsite")
                } else {
                    None
                };
                add_meta(
                    title,
                    format!("https://www.campuspick.com/contest/view?id={id}"),
                    None,
                    end_d,
                    None,
                    info,
                    "캠퍼스픽 마감일 · 원문 확인",
                    ExtraMeta {
                        attendance: att,
                        place,
                        eligibility: elig,
                        ..Default::default()
                    },
                );
            }
        }
        "thinkgood" => {
            let data: Value =
                serde_json::from_str(raw).map_err(|_| "씽굿 응답을 읽지 못했습니다")?;
            let arr = data["listJsonData"]
                .as_array()
                .or_else(|| data["data"].as_array())
                .ok_or("씽굿 목록이 없습니다")?;
            recognized = true;
            for item in arr {
                let proc_nm = item["process_nm"].as_str().unwrap_or("");
                if proc_nm.contains("종료")
                    || (proc_nm.contains("마감") && !proc_nm.contains("임박"))
                {
                    continue;
                }
                let pk = item["contest_pk"]
                    .as_str()
                    .map(|s| s.to_string())
                    .or_else(|| item["contest_pk"].as_u64().map(|n| n.to_string()))
                    .unwrap_or_default();
                if pk.is_empty() || !pk.bytes().all(|b| b.is_ascii_alphanumeric()) {
                    continue;
                }
                let title_raw = item["program_nm"].as_str().unwrap_or("");
                let title = title_raw.split_whitespace().collect::<Vec<_>>().join(" ");
                let (start_d, _) = parse_thinkgood_dt(item["accept_dt"].as_str().unwrap_or(""));
                let (end_d, end_t) = parse_thinkgood_dt(item["finish_dt"].as_str().unwrap_or(""));
                let host = item["host_company"].as_str().unwrap_or("").trim();
                let field = item["contest_field_nm"].as_str().unwrap_or("").trim();
                let prize = item["prize_money"].as_str().unwrap_or("").trim();
                let qual_raw = item["enter_qualified_nm"].as_str().unwrap_or("");
                let elig = if qual_raw.contains("제한 없음") {
                    "제한 없음".into()
                } else {
                    qual_raw
                        .split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty() && *s != "기타" && *s != "동 연령대 청소년")
                        .take(4)
                        .collect::<Vec<_>>()
                        .join(" · ")
                };
                let parts: Vec<String> = [
                    (!field.is_empty()).then_some(field.to_string()),
                    (!host.is_empty()).then_some(host.to_string()),
                    (!prize.is_empty()).then(|| format!("상금 {prize}")),
                ]
                .into_iter()
                .flatten()
                .collect();
                add_meta(
                    &title,
                    format!(
                        "https://www.thinkcontest.com/thinkgood/user/contest/view.do?contest_pk={pk}"
                    ),
                    start_d,
                    end_d,
                    end_t,
                    if parts.is_empty() {
                        "씽굿 공모전".into()
                    } else {
                        parts.join(" · ")
                    },
                    "씽굿 접수 기간 · 상세 요강 확인",
                    ExtraMeta {
                        eligibility: elig,
                        deadline_kind: if end_d.is_some() && end_t.is_some() {
                            Some("registration")
                        } else {
                            None
                        },
                        ..Default::default()
                    },
                );
            }
        }
        "allcon" => {
            let data: Value =
                serde_json::from_str(raw).map_err(|_| "올콘 응답을 읽지 못했습니다")?;
            let arr = data["rows"].as_array().ok_or("올콘 목록이 없습니다")?;
            recognized = true;
            for item in arr {
                let status_txt = Html::parse_fragment(item["cl_status"].as_str().unwrap_or(""))
                    .root_element()
                    .text()
                    .collect::<String>();
                if status_txt.contains("종료")
                    || (status_txt.contains("마감")
                        && !status_txt.contains("오늘마감")
                        && !status_txt.contains("마감임박"))
                {
                    continue;
                }
                let title_frag = Html::parse_fragment(item["cl_title"].as_str().unwrap_or(""));
                let Some(a) = title_frag.select(sel!("a[href]")).next() else {
                    continue;
                };
                let href_raw = a.value().attr("href").unwrap_or("").trim();
                let href_path = href_raw.split('?').next().unwrap_or(href_raw);
                if !href_path.starts_with("/hit/contest/")
                    && !href_path.starts_with("/view/contest/")
                {
                    continue;
                }
                let title = clean_text(a);
                let host = Html::parse_fragment(item["cl_host"].as_str().unwrap_or(""))
                    .root_element()
                    .text()
                    .collect::<String>()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                let cate_frag = Html::parse_fragment(item["cl_cate"].as_str().unwrap_or(""));
                let mut fields = Vec::new();
                let mut elig_parts = Vec::new();
                for sp in cate_frag.select(sel!("span.cl_cate")) {
                    let t = clean_text(sp);
                    if matches!(
                        t.as_str(),
                        "대학생" | "대학원생" | "일반인" | "제한없음" | "청소년" | "고등학생"
                    ) {
                        elig_parts.push(t);
                    } else if !t.is_empty() && !t.starts_with("기타") {
                        fields.push(t);
                    }
                }
                let date_str = item["cl_date"].as_str().unwrap_or("");
                let (start_d, end_d) = if let Some((l, r)) = date_str.split_once('~') {
                    (parse_yy_mm_dd(l), parse_yy_mm_dd(r))
                } else {
                    (None, parse_yy_mm_dd(date_str))
                };
                let mut info_parts = fields;
                if !host.is_empty() {
                    info_parts.push(host);
                }
                let srl = item["cl_srl"].as_str().unwrap_or("").trim();
                let canonical_path = if href_path.starts_with("/hit/contest/")
                    && !srl.is_empty()
                    && srl.bytes().all(|b| b.is_ascii_digit())
                {
                    format!("/view/contest/{srl}")
                } else {
                    href_path.to_string()
                };
                add_meta(
                    &title,
                    known_site("www.all-con.co.kr", &canonical_path),
                    start_d,
                    end_d,
                    None,
                    if info_parts.is_empty() {
                        "올콘 공모전".into()
                    } else {
                        info_parts.join(" · ")
                    },
                    "올콘 접수 기간 기준",
                    ExtraMeta {
                        eligibility: elig_parts.join(" · "),
                        ..Default::default()
                    },
                );
            }
        }
        _ => return Err("지원하지 않는 목록".into()),
    }
    if !recognized {
        return Err("공고 형식이 바뀌어 확인이 필요합니다".into());
    }
    Ok(out)
}

pub fn query(key: &str) -> Result<Vec<Value>, String> {
    let url = FEEDS
        .iter()
        .find(|f| f.0 == key)
        .ok_or("지원하지 않는 목록")?
        .1;
    let (_, _, _, body) = feed_cache::fetch_feed_conditional(key, url, None, None)?;
    parse(key, &body, Utc::now())
}

pub fn public_page(url: &str) -> Result<String, String> {
    feed_cache::fetch_url_conditional(url, None, None).map(|(_, _, _, body)| body)
}
