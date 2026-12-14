//! 전송 전 미리 본 공개 공고 한 건과 선택한 워커만 연결한다.
use crate::{Cache, ORIGIN, VERSION, send};
use chrono::{NaiveDate, NaiveTime};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};
use tiny_http::Request;
#[cfg(windows)]
#[path = "worker_process.rs"]
mod process;
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Provider {
    Claude,
    Deepseek,
    Agy,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Prepare {
    source: String,
    link: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Compare {
    ticket: String,
    provider: Provider,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    deadline: String,
    time: String,
    announcement: String,
    eligibility: String,
    suggestion: String,
    check: String,
}
impl Answer {
    fn parse(mut body: Value) -> Result<Self, String> {
        let bad = "답의 형식이 맞지 않아 일정에 넣지 않았습니다.";
        if let Some(s) = body.as_str() {
            let s = s.trim();
            let text = s
                .strip_prefix("```json")
                .or_else(|| s.strip_prefix("```"))
                .and_then(|s| s.strip_suffix("```"))
                .unwrap_or(s);
            body = serde_json::from_str(text).map_err(|_| bad)?;
        }
        let answer: Self = serde_json::from_value(body).map_err(|_| bad)?;
        for date in [&answer.deadline, &answer.announcement] {
            if !date.is_empty()
                && (date.len() != 10
                    || date.parse::<NaiveDate>().is_err()
                    || !("1900-01-01"..="2199-12-31").contains(&date.as_str()))
            {
                return Err(bad.into());
            }
        }
        if !answer.time.is_empty()
            && (answer.deadline.is_empty()
                || answer.time.len() != 5
                || NaiveTime::parse_from_str(&answer.time, "%H:%M").is_err())
        {
            return Err(bad.into());
        }
        for text in [&answer.eligibility, &answer.suggestion, &answer.check] {
            if text.trim().is_empty() || text.len() > 1500 || text.chars().any(char::is_control) {
                return Err(bad.into());
            }
        }
        Ok(answer)
    }
}
struct Brief {
    ticket: String,
    at: Instant,
    notice: Value,
    used: Vec<Provider>,
}
#[derive(Default)]
struct Desk {
    brief: Option<Brief>,
    active: Vec<Provider>,
}
impl Desk {
    fn claim(&mut self, call: &Compare, now: Instant) -> Result<Value, String> {
        let brief = self
            .brief
            .as_mut()
            .filter(|b| {
                b.ticket == call.ticket
                    && now.saturating_duration_since(b.at) < Duration::from_secs(600)
            })
            .ok_or("공고를 다시 열고 전송 내용을 확인하세요.")?;
        if self.active.contains(&call.provider) {
            return Err("이 워커가 앞선 요청을 처리 중입니다.".into());
        }
        if brief.used.contains(&call.provider) {
            return Err("이미 보낸 요청입니다. 다시 보내려면 공고를 다시 열어 주세요.".into());
        }
        brief.used.push(call.provider);
        self.active.push(call.provider);
        Ok(brief.notice.clone())
    }
}
fn desk() -> &'static Mutex<Desk> {
    static DESK: OnceLock<Mutex<Desk>> = OnceLock::new();
    DESK.get_or_init(Mutex::default)
}
struct Release(Provider);
impl Drop for Release {
    fn drop(&mut self) {
        desk()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .active
            .retain(|p| *p != self.0);
    }
}
fn extract_for(url: &str, raw: &str) -> String {
    contest_day::detail_extract::fast_excerpt_for_url(url, raw, 9000)
}
#[cfg(test)]
fn extract(raw: &str) -> String {
    contest_day::detail_extract::fast_excerpt(raw, 9000)
}
fn allowed_item_link(source: &str, link: &str) -> bool {
    contest_day::public_link(link)
        || (matches!(source, "devevent" | "hackclub" | "thinkgood")
            && contest_day::discovered_link_ok(link))
}
fn in_cache(cache: &Cache, req: &Prepare) -> Result<Value, String> {
    let unavailable = "최신 공고를 찾을 수 없습니다. 공고 찾기로 목록을 갱신하세요.";
    if !allowed_item_link(&req.source, &req.link) {
        return Err(unavailable.into());
    }
    let find_in = |data: &Value| -> Option<Value> {
        data["items"]
            .as_array()
            .and_then(|items| items.iter().find(|x| x["link"] == req.link))
            .cloned()
    };
    let mem_item = cache
        .lock()
        .ok()
        .and_then(|c| {
            c.get(&req.source)
                .filter(|(t, _)| t.elapsed() < Duration::from_secs(21600))
                .and_then(|(_, raw)| serde_json::from_str::<Value>(raw).ok())
        })
        .and_then(|v| find_in(&v));
    let item = match mem_item {
        Some(v) => v,
        None => contest_day::feed_cache::read_cached_feed(&req.source)
            .and_then(|cf| cf.items.into_iter().find(|x| x["link"] == req.link))
            .ok_or(unavailable)?,
    };
    let mut public = json!({});
    for key in [
        "title",
        "link",
        "date",
        "time",
        "basis",
        "info",
        "deadlineKind",
    ] {
        public[key] = item[key].clone();
    }
    Ok(public)
}
fn prepare_notice(cache: &Cache, req: &Prepare) -> Result<Value, String> {
    let mut notice = in_cache(cache, req)?;
    let url = if req.link.ends_with(".devpost.com/") {
        format!("{}rules", req.link)
    } else if let Some(rest) = req
        .link
        .strip_prefix("https://eval.ai/web/challenges/challenge-page/")
        && let Some(id) = rest.split('/').next()
        && !id.is_empty()
        && id.bytes().all(|b| b.is_ascii_digit())
    {
        format!("https://eval.ai/api/challenges/challenge/{id}/")
    } else {
        req.link.clone()
    };
    let page_res = if contest_day::public_link(&url) {
        contest_day::feed_cache::public_page_cached(&url)
    } else if matches!(req.source.as_str(), "devevent" | "hackclub" | "thinkgood") {
        contest_day::feed_cache::public_discovered_page_cached(&url)
    } else {
        return Ok(notice);
    };
    if let Ok(raw) = page_res {
        let excerpt = extract_for(&url, &raw);
        let title = notice["title"].as_str().unwrap_or("");
        let det = contest_day::detail_extract::extract_deterministic(&url, title, &raw);
        if !excerpt.is_empty() {
            notice["excerpt"] = json!(excerpt);
            notice["detailLink"] = json!(url);
        }
        notice["deterministic"] = det;
    }
    Ok(notice)
}
fn prepare(cache: &Cache, req: Prepare) -> Result<Value, String> {
    let notice = prepare_notice(cache, &req)?;
    let ticket = std::collections::hash_map::RandomState::new();
    use std::hash::BuildHasher;
    let ticket = format!("{:016x}", ticket.hash_one(&req.link));
    desk().lock().map_err(|_| "공고 확인 중입니다.")?.brief = Some(Brief {
        ticket: ticket.clone(),
        at: Instant::now(),
        notice: notice.clone(),
        used: Vec::new(),
    });
    Ok(json!({"ticket":ticket,"notice":notice}))
}
fn dispatch(path: &str, raw: &[u8], cache: &Cache, test: bool) -> Result<Value, String> {
    let bad = "요청 항목을 확인하세요.";
    if path == "/inspect" {
        let notice = prepare_notice(cache, &serde_json::from_slice(raw).map_err(|_| bad)?)?;
        return Ok(json!({ "notice": notice }));
    }
    if path == "/brief" {
        return prepare(cache, serde_json::from_slice(raw).map_err(|_| bad)?);
    }
    if test || !cfg!(windows) {
        return Err("시험 서버에서는 외부 워커를 호출하지 않습니다.".into());
    }
    let call: Compare = serde_json::from_slice(raw).map_err(|_| bad)?;
    let data = desk()
        .lock()
        .map_err(|_| bad)?
        .claim(&call, Instant::now())?;
    let _release = Release(call.provider);
    #[cfg(windows)]
    return process::analyze(call.provider, &data);
    #[cfg(not(windows))]
    Err("Windows에서 사용할 수 있습니다.".into())
}
pub fn handle(mut req: Request, cache: Cache, test: bool) {
    let header = |name: &'static str, value: &str| {
        req.headers()
            .iter()
            .any(|h| h.field.equiv(name) && h.value.as_str() == value)
    };
    let mime = "application/json; charset=utf-8";
    if req.method().as_str() != "POST"
        || !header("Origin", ORIGIN)
        || !header("X-Calendar", VERSION)
        || !header("Content-Type", "application/json")
        || !matches!(req.body_length(), Some(1..=4096))
    {
        return send(
            req,
            403,
            mime,
            json!({"error":"모아 창에서 공고를 선택하세요."}).to_string(),
        );
    }
    std::thread::spawn(move || {
        use std::io::Read;
        let mut raw = vec![];
        let res = req
            .as_reader()
            .take(4097)
            .read_to_end(&mut raw)
            .map_err(|_| "요청을 읽지 못했습니다.".to_string())
            .and_then(|_| dispatch(req.url(), &raw, &cache, test));
        match res {
            Ok(data) => send(req, 200, mime, data.to_string()),
            Err(msg) => send(req, 409, mime, json!({"error":msg}).to_string()),
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selected_public_item_only() {
        let cache = Cache::default();
        let key = "devpost".to_string();
        let link = "https://sample.devpost.com/".to_string();
        if let Ok(mut c) = cache.lock() {
            c.insert(key.clone(),(Instant::now(),json!({"items":[{"link":link,"title":"시험","lesson":"개인 메모"},{"link":"https://other.devpost.com/","title":"별도공고"}]}).to_string()));
        }
        let public = in_cache(
            &cache,
            &Prepare {
                source: key.clone(),
                link,
            },
        )
        .ok();
        assert_eq!(public.as_ref().map(|v| &v["title"]), Some(&json!("시험")));
        assert!(
            public
                .is_some_and(|v| v.get("lesson").is_none() && !v.to_string().contains("별도공고"))
        );
        assert!(
            in_cache(
                &cache,
                &Prepare {
                    source: key,
                    link: "https://gone.devpost.com/".into()
                }
            )
            .is_err()
        );
        assert!(
            serde_json::from_value::<Compare>(
                json!({"provider":"claude","ticket":"a","text":"임의 입력"})
            )
            .is_err()
        );
        assert!(
            serde_json::from_value::<Compare>(json!({"provider":"shell","ticket":"a"})).is_err()
        );
        assert!(dispatch("/compare", b"{}", &cache, true).is_err());
        assert_eq!(
            extract(
                "<main>모집 <script>금지</script><span hidden>숨김</span><strong>공고</strong></main>"
            ),
            "모집 공고"
        );
    }
    #[test]
    fn one_call_per_provider_and_ticket() {
        let now = Instant::now();
        let mut d = Desk {
            brief: Some(Brief {
                ticket: "a".into(),
                at: now,
                notice: json!({}),
                used: vec![],
            }),
            active: vec![],
        };
        let mut call = Compare {
            ticket: "b".into(),
            provider: Provider::Agy,
        };
        assert!(d.claim(&call, now).is_err());
        call.ticket = "a".into();
        assert!(d.claim(&call, now).is_ok());
        assert!(d.claim(&call, now).is_err());
        d.active.clear();
        assert!(d.claim(&call, now).is_err());
        call.provider = Provider::Deepseek;
        assert!(d.claim(&call, now + Duration::from_secs(600)).is_err());
        assert!(d.claim(&call, now).is_ok());
    }
    #[test]
    fn bad_dates_and_instructions_rejected() {
        let mut a = json!({"deadline":"2027-02-29","time":"","announcement":"","eligibility":"미확인","suggestion":"시연","check":"시간 확인"});
        assert!(Answer::parse(a.clone()).is_err());
        a["deadline"] = json!("");
        a["time"] = json!("10:00");
        assert!(Answer::parse(a.clone()).is_err());
        a["time"] = json!("");
        assert!(Answer::parse(a.clone()).is_ok());
        a["stage"] = json!("제출 완료");
        assert!(Answer::parse(a).is_err());
    }
}
