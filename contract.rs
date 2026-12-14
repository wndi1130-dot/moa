//! 단일 진실 원천(Single Source of Truth): 단계, 일정 구분, 수집처 계약을 정의한다.
use crate::FEEDS;
use serde_json::{Value, json};

pub const VERSION: &str = "ContestDay.1";
pub const INSTANCE_ID: &str = "moa-desktop-2";
pub const ALLOWED_STAGES: &[&str] = &[
    "준비 중",
    "제출 완료",
    "결과 대기",
    "선정",
    "수상",
    "미선정",
    "보류",
];

pub const EVENT_KINDS: &[(&str, &str, &str)] = &[
    ("마감", "마감", "deadline"),
    ("준비", "준비 목표", "prep"),
    ("안내", "안내", "info"),
    ("후속", "후속 일정", "follow"),
];

pub fn is_valid_stage(stage: &str) -> bool {
    ALLOWED_STAGES.contains(&stage)
}

pub fn contract_json() -> Value {
    let feeds: Vec<Value> = FEEDS
        .iter()
        .map(|(k, url)| json!({ "key": k, "url": url }))
        .collect();
    let kinds: Vec<Value> = EVENT_KINDS
        .iter()
        .map(|(key, week_label, role)| json!({ "key": key, "weekLabel": week_label, "role": role }))
        .collect();
    json!({
        "version": VERSION,
        "instance": INSTANCE_ID,
        "stages": ALLOWED_STAGES,
        "kinds": kinds,
        "feeds": feeds
    })
}
