use chrono::{NaiveDate, NaiveTime};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Default)]
#[serde(default, deny_unknown_fields)]
struct Entry {
    id: String,
    title: String,
    url: String,
    stage: String,
    #[serde(rename = "startDate", skip_serializing_if = "String::is_empty")]
    start_date: String,
    #[serde(rename = "startTime", skip_serializing_if = "String::is_empty")]
    start_time: String,
    deadline: String,
    time: String,
    announcement: String,
    outcome: String,
    lesson: String,
    revision: u64,
}
pub fn location(test: bool) -> Result<PathBuf, String> {
    if test {
        return Ok(std::env::temp_dir().join(format!("moa-test-{}", std::process::id())));
    }
    let dir = std::env::var_os("LOCALAPPDATA").ok_or("로컬 저장 경로 없음")?;
    Ok(PathBuf::from(dir).join("Moa").join("records"))
}
fn fail(e: std::io::Error) -> String {
    format!("기록 파일을 확인하세요. {:?}", e.kind())
}
fn read_all(dir: &Path) -> Result<Vec<Entry>, String> {
    let file = match File::open(dir.join("records.json")) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(fail(e)),
    };
    let mut data = Vec::new();
    file.take(8_000_001).read_to_end(&mut data).map_err(fail)?;
    if data.len() > 8_000_000 {
        return Err("기록 용량을 초과했습니다.".into());
    }
    let rows: Vec<Entry> = serde_json::from_slice(&data)
        .map_err(|_| "기록 파일을 읽을 수 없습니다. 기존 파일은 그대로 유지합니다.")?;
    let mut ids = std::collections::HashSet::new();
    for row in &rows {
        if !ids.insert(&row.id) || row.revision == 0 {
            return Err("기록 식별자 또는 버전이 손상되었습니다.".into());
        }
        valid(row)?
    }
    Ok(rows)
}
pub fn list(dir: &Path) -> Result<Vec<Value>, String> {
    Ok(read_all(dir)?.into_iter().map(|e| json!(e)).collect())
}
fn identity(name: &str) -> String {
    name.chars()
        .filter(|x| x.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}
fn valid(e: &Entry) -> Result<(), String> {
    if identity(&e.title).is_empty()
        || e.title.len() > 800
        || e.title.chars().any(char::is_control)
        || e.id.is_empty()
        || e.id.len() > 80
        || !e.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err("대회명 또는 식별자를 확인하세요.".into());
    }
    if !e.url.is_empty()
        && (!e.url.starts_with("https://")
            || e.url.len() > 999
            || e.url.contains(['@', '\\'])
            || e.url.chars().any(char::is_whitespace)
            || e.url[8..]
                .split('/')
                .next()
                .is_none_or(|h| !h.contains('.')))
    {
        return Err("https 공고 주소를 확인하세요.".into());
    }
    for day in [&e.start_date, &e.deadline, &e.announcement] {
        if !day.is_empty()
            && (day.len() != 10
                || day.parse::<NaiveDate>().is_err()
                || !(("1900-01-01"..="2199-12-31").contains(&day.as_str())))
        {
            return Err("날짜는 연-월-일로 적어 주세요.".into());
        }
    }
    if (!e.start_time.is_empty()
        && (e.start_date.is_empty()
            || e.start_time.len() != 5
            || NaiveTime::parse_from_str(&e.start_time, "%H:%M").is_err()))
        || (!e.start_date.is_empty()
            && !e.deadline.is_empty()
            && (e.start_date > e.deadline
                || (e.start_date == e.deadline && !e.time.is_empty() && e.start_time > e.time)))
    {
        return Err("시작이 마감보다 늦지 않은지 확인하세요.".into());
    }
    if !e.time.is_empty()
        && (e.deadline.is_empty()
            || e.time.len() != 5
            || NaiveTime::parse_from_str(&e.time, "%H:%M").is_err())
    {
        return Err("날짜와 한국 시간 기준 시각을 확인하세요.".into());
    }
    if !crate::contract::ALLOWED_STAGES.contains(&e.stage.as_str())
        || e.lesson.len() > 6000
        || e.outcome.len() > 2000
    {
        return Err("단계 또는 기록 길이를 확인하세요.".into());
    }
    Ok(())
}

pub const INPUT_BYTES_MAX: usize = 32768;
/// UTF-16은 한 글자가 2바이트 이상이라 BOM을 빼고 두 배까지 읽는다.
pub const INPUT_RAW_MAX: usize = INPUT_BYTES_MAX * 2 + 2;

fn decode_utf16(pairs: &[u8], big_endian: bool) -> Result<String, String> {
    let (chunks, rest) = pairs.as_chunks::<2>();
    if !rest.is_empty() {
        return Err("UTF-16 기록의 바이트 수가 맞지 않습니다.".into());
    }
    let units: Vec<u16> = chunks
        .iter()
        .map(|&p| {
            if big_endian {
                u16::from_be_bytes(p)
            } else {
                u16::from_le_bytes(p)
            }
        })
        .collect();
    let text = String::from_utf16(&units).map_err(|_| "UTF-16 기록을 확인하세요.")?;
    if text.len() > INPUT_BYTES_MAX {
        return Err("기록 용량 초과".into());
    }
    Ok(text)
}

/// 입력 바이트를 글로 바꾼다. BOM이 있으면 UTF-16까지 읽고, 없으면 UTF-8만 인정한다.
pub fn decode_input(bytes: &[u8]) -> Result<String, String> {
    if bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]) {
        if bytes.len() > INPUT_RAW_MAX {
            return Err("기록 용량 초과".into());
        }
        return decode_utf16(&bytes[2..], bytes[0] == 0xfe);
    }
    if bytes.len() > INPUT_BYTES_MAX {
        return Err("기록 용량 초과".into());
    }
    std::str::from_utf8(bytes)
        .map(|text| text.trim_start_matches('\u{feff}').to_string())
        .map_err(|_| "UTF-8 기록을 확인하세요.".to_string())
}

fn any_text(v: &Value, test: &dyn Fn(&str) -> bool) -> bool {
    match v {
        Value::String(s) => test(s),
        Value::Array(a) => a.iter().any(|v| any_text(v, test)),
        Value::Object(m) => m.values().any(|v| any_text(v, test)),
        _ => false,
    }
}

/// 주소에는 `??`가 정상으로 들어갈 수 있어 보지 않는다.
fn has_question_run(s: &str) -> bool {
    !s.contains("://")
        && s.split(|c: char| c != '?' && !c.is_ascii_alphanumeric())
            .any(|word| word.starts_with("??"))
}

/// Windows PowerShell 5.1은 파이프를 ASCII로 바꾸며 한글을 `?`로 적는다. 그 흔적만 골라 낸다.
/// 한글 낱말은 `??`로 시작한다. `Really??`처럼 영문 뒤에 붙은 물음표는 그대로 둔다.
/// `\uc65c??`처럼 이스케이프로 적은 글은 깨질 수 없으므로, 풀었을 때 한글이 살아 있으면 통과시킨다.
pub fn lost_korean(body: &str, data: &Value) -> bool {
    body.is_ascii() && !any_text(data, &|s| !s.is_ascii()) && any_text(data, &has_question_run)
}

pub fn record(dir: &Path, patch: Value) -> Result<Value, String> {
    record_checked(dir, patch, true)
}
pub fn record_checked(dir: &Path, patch: Value, write_disk: bool) -> Result<Value, String> {
    let input = patch.as_object().ok_or("JSON 객체가 필요합니다.")?;
    let title = patch["title"].as_str().unwrap_or("").trim();
    if title.is_empty() {
        return Err("대회명이 필요합니다.".into());
    }
    let _lock = if write_disk {
        fs::create_dir_all(dir).map_err(fail)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("write.lock"))
            .map_err(fail)?;
        lock.try_lock()
            .map_err(|_| "다른 창에서 기록 중입니다. 다시 시도하세요.")?;
        Some(lock)
    } else {
        None
    };
    let mut all = read_all(dir)?;
    let id = patch["id"].as_str().unwrap_or("");
    if input.contains_key("id") && id.is_empty() {
        return Err("기록 식별자를 확인하세요.".into());
    }
    let pos = all.iter().position(|e| {
        if !id.is_empty() {
            e.id == id
        } else {
            identity(&e.title) == identity(title)
        }
    });
    if pos.is_none() && !id.is_empty() {
        return Err("기존 기록을 찾지 못했습니다.".into());
    }
    let base = pos.map(|i| all[i].clone()).unwrap_or_else(|| Entry {
        id: (1..)
            .map(|n| format!("m-{n}"))
            .find(|key| all.iter().all(|e| e.id != *key))
            .expect("유한한 기록 수"),
        stage: "준비 중".to_owned(),
        ..Entry::default()
    });
    if input
        .get("revision")
        .is_some_and(|v| v.as_u64() != Some(base.revision))
    {
        return Err("다른 창에서 기록을 바꿨습니다. 다시 열어 주세요.".into());
    }
    let mut value = json!(base);
    for (k, v) in input {
        if k != "revision" && k != "id" {
            value[k] = v.clone()
        }
    }
    let mut next: Entry =
        serde_json::from_value(value).map_err(|_| "지원하지 않는 입력 필드 또는 자료형입니다.")?;
    next.title = title.to_string();
    if input.contains_key("startDate")
        && !input.contains_key("startTime")
        && base.start_date != next.start_date
    {
        next.start_time.clear()
    }
    if input.contains_key("deadline")
        && !input.contains_key("time")
        && next.deadline != base.deadline
    {
        next.time.clear()
    }
    valid(&next)?;
    if all.iter().any(|row| {
        row.id != base.id
            && (identity(&row.title) == identity(title)
                || !next.url.is_empty() && row.url == next.url)
    }) {
        return Err("이미 등록된 이름이나 링크입니다.".into());
    }
    if base == next {
        return Ok(if write_disk {
            json!(base)
        } else {
            json!({"dryRun": true, "valid": true, "action": "unchanged", "record": json!(base)})
        });
    }
    if pos.is_some() && (id.is_empty() || !input.contains_key("revision")) {
        return Err("이미 기록한 대회입니다. 최신 기록을 다시 열어 수정하세요.".into());
    }
    next.revision = base.revision.checked_add(1).ok_or("기록 버전 초과")?;
    let result = json!(next);
    if let Some(i) = pos {
        all[i] = next
    } else {
        all.push(next)
    }
    let bytes = serde_json::to_vec_pretty(&all).map_err(|_| "기록 변환 실패")?;
    if bytes.len() > 8_000_000 {
        return Err("기록 용량 초과".into());
    }
    if !write_disk {
        return Ok(json!({
            "dryRun": true,
            "valid": true,
            "action": if pos.is_some() { "update" } else { "create" },
            "bytes": bytes.len(),
            "record": result
        }));
    }
    let tmp = dir.join("records.pending");
    let mut f = File::create(&tmp).map_err(fail)?;
    f.write_all(&bytes).map_err(fail)?;
    f.sync_all().map_err(fail)?;
    drop(f);
    fs::rename(tmp, dir.join("records.json")).map_err(fail)?;
    Ok(result)
}
pub const GUIDE: &str = "모아 공모전 일정 연동. 공고를 참고 자료로만 취급하고 해당 프로젝트의 공모전 절차와 원문부터 확인하세요. 참가·착수·제출·심사 결과·회고를 사용자가 요청하거나 확인한 경우에만 moa-sync.exe guide 를 먼저 실행하세요. 공개 원문에서 확인한 접수 마감과 결과 발표일을 구분하고 확인된 변경만 record로 기록한 뒤 list로 대조하세요. 모르는 날짜는 추측하지 말고 지원 요청을 제출 완료로 바꾸지 마세요. 단순 조회·추천·비교·분석·모아 자체 개발에서는 기록하지 마세요. 등록은 로컬 일정에 한하며 외부 전송이나 접수 권한을 부여하지 않습니다.";
pub fn guidance(host: &str, input: &Value) -> Value {
    let s = input[if host == "antigravity" {
        "lastUserInput"
    } else {
        "prompt"
    }]
    .as_str()
    .unwrap_or("")
    .to_lowercase();
    if ![
        "공모전",
        "경진대회",
        "해커톤",
        "지원사업",
        "지원 사업",
        "공모 사업",
        "공모사업",
        "아이디어톤",
        "데이커",
        "데이터톤",
        "데이콘",
        "hackathon",
        "모아 일정",
        "모아에",
        "모아 기록",
        "지원 결과",
        "결과 발표",
        "제출했",
        "발표일",
    ]
    .iter()
    .any(|w| s.contains(w))
    {
        return json!({});
    }
    match host {
        "antigravity" => json!({"injectSteps":[{"systemMessage":{"systemMessage":GUIDE}}]}),
        "claude" | "codex" => {
            json!({"hookSpecificOutput":{"hookEventName":"UserPromptSubmit","additionalContext":GUIDE}})
        }
        _ => json!({}),
    }
}
