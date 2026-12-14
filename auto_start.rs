//! 사용자가 명확히 참가를 요청한 때에만 로컬 기록 하나를 추가한다.
use chrono::{FixedOffset, NaiveDate, NaiveTime, Utc};
use contest_day::journal;
use serde_json::{Value, json};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

fn clean(s: &str) -> &str {
    s.trim_matches(|c: char| {
        c.is_whitespace() || matches!(c, '#' | '*' | '|' | ':' | '：' | '\u{feff}')
    })
}
fn is_start(s: &str) -> bool {
    let line = s
        .trim()
        .trim_end_matches(['.', '!'])
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    [
        "이 공모전",
        "이 대회",
        "이 해커톤",
        "이 경진대회",
        "이 지원사업",
        "이 지원 사업",
    ]
    .iter()
    .any(|name| {
        line.strip_prefix(name).is_some_and(|rest| {
            matches!(
                rest,
                " 하자"
                    | " 시작하자"
                    | " 참가하자"
                    | " 나가자"
                    | " 지원하자"
                    | " 도전하자"
                    | " 해보자"
                    | " 해 보자"
            )
        })
    })
}
fn local_file(input: &Value) -> Option<String> {
    let cwd = if let Some(path) = input["cwd"].as_str().filter(|s| !s.is_empty()) {
        PathBuf::from(path)
    } else if let Some([p]) = input["workspacePaths"].as_array().map(Vec::as_slice) {
        PathBuf::from(p.as_str()?)
    } else {
        return None;
    };
    if !cwd.is_absolute() || cwd.parent().is_none() || cwd.to_string_lossy().starts_with(r"\\") {
        return None;
    }
    let mut file = None;
    // 한 폴더에서만 찾는다. 하위 폴더·부모·링크는 따라가지 않는다.
    for (n, item) in fs::read_dir(cwd).ok()?.enumerate() {
        if n >= 512 {
            return None;
        }
        let entry = item.ok()?;
        let name = entry
            .file_name()
            .to_string_lossy()
            .to_lowercase()
            .replace([' ', '_', '-'], "");
        let Some((stem, ext)) = name.rsplit_once('.') else {
            continue;
        };
        if ![
            "공고문",
            "모집공고",
            "공식공고",
            "대회공고",
            "공고",
            "공모전공고",
            "참가공고",
            "모집요강",
            "대회요강",
            "공모요강",
        ]
        .iter()
        .any(|s| stem.contains(s))
        {
            continue;
        }
        if file.is_some() || !matches!(ext, "md" | "txt") || !entry.file_type().ok()?.is_file() {
            return None;
        }
        let meta = entry.metadata().ok()?;
        if meta.len() > 65536 {
            return None;
        }
        #[cfg(windows)]
        if std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x400 != 0 {
            return None;
        }
        file = Some(entry.path());
    }
    let mut text = String::new();
    fs::File::open(file?)
        .ok()?
        .take(65537)
        .read_to_string(&mut text)
        .ok()?;
    (text.len() <= 65536).then_some(text)
}
fn field<'a>(row: &'a str, names: &[&str]) -> Option<&'a str> {
    for name in names {
        if let Some(rest) = row.strip_prefix(name)
            && (rest.is_empty() || rest.starts_with([' ', '\t', ':', '：', '|', '*']))
        {
            return Some(clean(rest));
        }
    }
    None
}
fn local_stamp(value: &str) -> Option<(NaiveDate, String)> {
    let v = value
        .trim()
        .replace("년 ", "년")
        .replace("월 ", "월")
        .replacen(". ", ".", 2)
        .replace(['.', '/', '년', '월'], "-")
        .replace('일', "")
        .replace("(한국 시간)", "")
        .replace("(한국시간)", "")
        .replace("(KST)", "")
        .replace(" KST", "")
        .replace(" 한국 시간", "")
        .replace(" 한국시간", "")
        .replace("시 ", "시");
    let text = v
        .trim()
        .trim_end_matches("까지")
        .trim()
        .trim_end_matches('-');
    let (day, clock) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let date = NaiveDate::parse_from_str(day.trim_end_matches('-'), "%Y-%m-%d").ok()?;
    let time = clock.trim();
    if time.is_empty() {
        return Some((date, String::new()));
    }
    let (offset, t) = if let Some(s) = time.strip_prefix("오후") {
        (Some(12), s.trim())
    } else if let Some(s) = time.strip_prefix("오전") {
        (Some(0), s.trim())
    } else {
        (None, time)
    };
    let t = t.replace('시', ":").trim_end_matches('분').to_owned();
    let (h, m) = t.split_once(':')?;
    if h.len() > 2
        || (!m.is_empty() && m.len() != 2)
        || !h.bytes().chain(m.bytes()).all(|x| x.is_ascii_digit())
    {
        return None;
    }
    let mut hour = h.parse::<u32>().ok()?;
    if let Some(delta) = offset {
        if !(1..=12).contains(&hour) {
            return None;
        }
        hour = hour % 12 + delta;
    }
    let minute = if m.is_empty() { 0 } else { m.parse().ok()? };
    Some((
        date,
        NaiveTime::from_hms_opt(hour, minute, 0)?
            .format("%H:%M")
            .to_string(),
    ))
}
fn parse(text: &str, now: chrono::NaiveDateTime) -> Option<Value> {
    if text.len() > 65536 {
        return None;
    }
    let compact = text
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase();
    if [
        "저장하지",
        "등록하지",
        "기록하지",
        "하지마",
        "하지말",
        "건드리지",
        "취소",
        "보류",
        "연습용예시",
        "변경예정",
        "미동부",
        "미서부",
        "현지시간",
        "태평양시간",
        "utc",
        "gmt",
        "pst",
        "pdt",
        "est기준",
        "edt기준",
    ]
    .iter()
    .any(|word| compact.contains(word))
    {
        return None;
    }
    let (mut title, mut due, mut announcement, mut url) = (None, None, None, None);
    let mut start = None;
    for line in text.lines() {
        let row = clean(line.trim().trim_start_matches(['-', '•', '·']));
        if let Some(v) = field(
            row,
            &[
                "행사명",
                "대회명",
                "공모전명",
                "공모명",
                "사업명",
                "해커톤명",
                "공고명",
                "공모전 이름",
                "대회 이름",
            ],
        ) {
            if title.replace(v).is_some() || v.chars().count() < 2 || v.contains(['|', '<', '>']) {
                return None;
            }
        } else if let Some(v) = field(
            row,
            &[
                "신청 시작일",
                "신청 시작",
                "접수 시작일",
                "접수 시작",
                "제출 시작",
                "접수 개시",
                "시작일",
            ],
        ) {
            if start.replace(local_stamp(v)?).is_some() {
                return None;
            }
        } else if let Some(v) = field(
            row,
            &[
                "접수 마감일",
                "접수 마감",
                "접수마감일",
                "접수마감",
                "신청 마감일",
                "신청 마감",
                "참가 신청 마감",
                "제출 마감일",
                "제출 마감",
                "작품 제출 마감",
                "마감일",
                "마감",
            ],
        ) {
            if due.replace(local_stamp(v)?).is_some() {
                return None;
            }
        } else if let Some(v) = field(
            row,
            &[
                "심사 결과 공개 예정",
                "심사 결과 발표 예정일",
                "심사 결과 발표",
                "결과 발표 예정일",
                "결과 발표 예정",
                "결과 발표일",
                "결과 발표",
                "선정 결과 발표",
                "발표 예정일",
                "발표일",
                "수상자 발표",
            ],
        ) {
            if announcement.replace(local_stamp(v)?.0).is_some() {
                return None;
            }
        } else if let Some(v) = field(
            row,
            &[
                "공고 주소",
                "공식 주소",
                "공고 링크",
                "원문 주소",
                "공고 URL",
            ],
        ) {
            if url.replace(v).is_some() || !v.starts_with("https://") || v.contains(['?', '#', '@'])
            {
                return None;
            }
        } else if [
            "마감",
            "결과 발표",
            "발표일",
            "접수 기간",
            "접수기간",
            "신청 기간",
            "변경 공고",
            "제출 기한",
            "접수 기한",
            "조기 종료",
            "예산 소진",
            "시차",
            "선착순",
            "미확정",
        ]
        .iter()
        .any(|w| row.contains(w))
        {
            return None;
        }
    }
    let (deadline, time) = due?;
    let announcement = announcement?;
    if announcement <= deadline
        || deadline < now.date()
        || (deadline == now.date() && (time.is_empty() || time <= now.format("%H:%M").to_string()))
    {
        return None;
    }
    let mut value = json!({"title":title?,"deadline":deadline.to_string(),"time":time,"announcement":announcement.to_string(),"stage":"준비 중","url":url.unwrap_or("")});
    if let Some((day, t)) = start {
        if day >= deadline {
            return None;
        }
        value["startDate"] = json!(day.to_string());
        value["startTime"] = json!(t);
    }
    Some(value)
}
fn response(host: &str, context: &str) -> Value {
    if host == "antigravity" {
        json!({"injectSteps":[{"systemMessage":{"systemMessage":context}}]})
    } else {
        json!({"hookSpecificOutput":{"hookEventName":"UserPromptSubmit","additionalContext":context}})
    }
}
fn trace(dir: &Path, host: &str, status: &str) {
    if std::env::var("MOA_HOOK_TRACE").as_deref() != Ok("1") {
        return;
    }
    // 선택 진단에는 명령, 공고, 대화 본문, 계정 정보가 들어가지 않는다.
    let folder = dir.with_file_name("diagnostics");
    if fs::create_dir_all(&folder).is_err() {
        return;
    }
    let at = Utc::now();
    let stem = format!("{}-{}-{}", host, at.timestamp_micros(), std::process::id());
    let tmp = folder.join(format!("{stem}.pending"));
    let data = json!({"host":host,"status":status,"at":at.to_rfc3339()});
    if fs::write(&tmp, data.to_string()).is_ok() {
        let _ = fs::rename(tmp, folder.join(format!("{stem}.json")));
    }
}
pub fn handle(host: &str, input: &Value) -> Value {
    let key = if host == "antigravity" {
        "lastUserInput"
    } else {
        "prompt"
    };
    let user = input[key].as_str().unwrap_or("").trim();
    let (first, rest) = user.split_once('\n').unwrap_or((user, ""));
    if !is_start(first)
        || !input["agent_id"].is_null()
        || !input["parent_thread_id"].is_null()
        || input["rootConversationId"]
            .as_str()
            .is_some_and(|root| !root.is_empty() && Some(root) != input["conversationId"].as_str())
    {
        return journal::guidance(host, input);
    }
    let Ok(dir) = journal::location(false) else {
        return response(
            host,
            "모아의 저장 경로를 확인하지 못해 등록을 보류했습니다.",
        );
    };
    let Some(kst) = FixedOffset::east_opt(9 * 3600) else {
        return json!({});
    };
    let now = Utc::now().with_timezone(&kst).naive_local();
    let row = if rest.trim().is_empty() {
        local_file(input).and_then(|v| parse(&v, now))
    } else {
        parse(rest, now)
    };
    let Some(row) = row else {
        trace(&dir, host, "unconfirmed");
        return response(
            host,
            "모아 자동 기록을 보류했습니다. 공고가 하나인지, 마감과 발표일이 명확한지 확인하세요. 이미 받은 원문에 근거가 있다면 확인한 날짜를 알려 주세요. 불명확한 일정은 기록하지 말고 필요한 정보만 물어보세요. 외부 접수 권한은 없습니다.",
        );
    };
    let save = journal::record(&dir, row);
    let saved = save
        .ok()
        .filter(|r| journal::list(&dir).is_ok_and(|rows| rows.contains(r)));
    if let Some(r) = saved {
        trace(&dir, host, "verified");
        let value = |k: &str| r[k].as_str().unwrap_or("");
        return response(
            host,
            &format!(
                "모아 자동 기록 확인. 이 공고는 이미 로컬 달력에 준비 중으로 등록되어 있습니다. 마감 {} {} 한국 시간, 발표 예정 {}. 다시 쓰거나 명령을 실행할 필요가 없습니다. 사용자에게 자동 반영을 알리고 준비를 이어 가세요. 주최 측에 접수하거나 외부로 보내지 마세요.",
                value("deadline"),
                value("time"),
                value("announcement")
            ),
        );
    }
    trace(&dir, host, "unchanged");
    response(
        host,
        "모아 자동 기록을 확인하지 못했습니다. 기존 기록과의 충돌 또는 저장 오류일 수 있습니다. 기존 기록을 덮어쓰거나 새로 접수하지 말고 확인이 필요하다고 알려 주세요.",
    )
}
