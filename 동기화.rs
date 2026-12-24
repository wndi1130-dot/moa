use chrono::Utc;
use contest_day::{
    contract, feed_cache,
    journal::{self, guidance},
};
use serde_json::{Value, json};
use std::io::Read;
mod auto_start;

fn status_summary(dir: &std::path::Path) -> Result<Value, String> {
    let rows = journal::list(dir)?;
    let cached = feed_cache::read_all_cached();
    let today = Utc::now()
        .with_timezone(&chrono::FixedOffset::east_opt(9 * 3600).unwrap())
        .date_naive();
    let mut urgent = Vec::new();
    let mut drift = Vec::new();
    let cached_by_link: std::collections::HashMap<&str, &Value> = cached
        .values()
        .flat_map(|f| f.items.iter())
        .filter_map(|it| it["link"].as_str().map(|l| (l, it)))
        .collect();

    for r in &rows {
        let stage = r["stage"].as_str().unwrap_or("");
        let deadline = r["deadline"].as_str().unwrap_or("");
        if let Ok(d) = deadline.parse::<chrono::NaiveDate>()
            && matches!(stage, "준비 중" | "결과 대기" | "보류")
        {
            let diff = (d - today).num_days();
            if (-1..=7).contains(&diff) {
                urgent.push(json!({
                    "id": r["id"],
                    "title": r["title"],
                    "deadline": deadline,
                    "daysLeft": diff,
                    "stage": stage
                }));
            }
        }
        if let Some(url) = r["url"].as_str()
            && !url.is_empty()
            && let Some(latest) = cached_by_link.get(url)
        {
            let latest_date = latest["date"].as_str().unwrap_or("");
            let saved_time = r["time"].as_str().unwrap_or("");
            let latest_time = latest["time"].as_str().unwrap_or("");
            let date_diff = !latest_date.is_empty() && latest_date != deadline;
            let time_diff = !latest_date.is_empty()
                && latest_date == deadline
                && !latest_time.is_empty()
                && !saved_time.is_empty()
                && latest_time != saved_time;
            if date_diff || time_diff {
                drift.push(json!({
                    "id": r["id"],
                    "title": r["title"],
                    "savedDeadline": deadline,
                    "savedTime": saved_time,
                    "feedDeadline": latest_date,
                    "feedTime": latest_time
                }));
            }
        }
    }
    Ok(json!({
        "contractVersion": contract::VERSION,
        "totalRecords": rows.len(),
        "cachedFeeds": cached.len(),
        "urgent7Days": urgent,
        "deadlineDrift": drift
    }))
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_default();
    match cmd.as_str() {
        "guide" => println!("{}", include_str!("연동안내.md")),
        "contract" => println!("{}", contract::contract_json()),
        "claude" | "codex" | "antigravity" => {
            let mut buf = String::new();
            let _ = std::io::stdin().take(1_048_576).read_to_string(&mut buf);
            let input: Value =
                serde_json::from_str(buf.trim_start_matches('\u{feff}')).unwrap_or(Value::Null);
            let out = if args.next().as_deref() == Some("--auto-start") && args.next().is_none() {
                auto_start::handle(&cmd, &input)
            } else {
                guidance(&cmd, &input)
            };
            println!("{out}");
        }
        "list" => println!("{}", json!(journal::list(&journal::location(false)?)?)),
        "status" => println!("{}", status_summary(&journal::location(false)?)?),
        "search" => {
            let mut q = String::new();
            let mut limit = 12usize;
            while let Some(a) = args.next() {
                if a == "--limit" {
                    limit = args
                        .next()
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(12)
                        .clamp(1, 100);
                } else if q.is_empty() {
                    q = a;
                } else {
                    q.push(' ');
                    q.push_str(&a);
                }
            }
            let items = feed_cache::search_cached_or_snapshot(&q, limit);
            println!(
                "{}",
                json!({ "query": q, "count": items.len(), "items": items })
            );
        }
        "record" => {
            let mut file_path: Option<String> = None;
            let mut dry_run = false;
            while let Some(a) = args.next() {
                match a.as_str() {
                    "--file" => {
                        file_path = Some(args.next().ok_or("입력 경로 누락")?);
                    }
                    "--dry-run" => dry_run = true,
                    _ => {
                        return Err(
                            "record [--file 경로] [--dry-run] 또는 표준 입력을 사용하세요.".into(),
                        );
                    }
                }
            }
            let mut bytes = Vec::new();
            let input: Box<dyn Read> = match &file_path {
                Some(p) => {
                    Box::new(std::fs::File::open(p).map_err(|_| "입력 파일을 열 수 없습니다.")?)
                }
                None => Box::new(std::io::stdin()),
            };
            input
                .take(journal::INPUT_RAW_MAX as u64 + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| "입력 기록을 읽을 수 없습니다.")?;
            let body = journal::decode_input(&bytes)?;
            let data: Value = serde_json::from_str(&body).map_err(|_| "JSON 형식을 확인하세요.")?;
            if file_path.is_none() && journal::lost_korean(&body, &data) {
                return Err(
                    "한글이 `?`로 바뀌어 들어온 것 같습니다. JSON을 UTF-8 파일로 저장해 `moa-sync.exe record --file 경로`로 넘기세요. 원래 `??`가 맞는 글이어도 `--file`로 넘기면 저장됩니다.".into(),
                );
            }
            println!(
                "{}",
                journal::record_checked(&journal::location(false)?, data, !dry_run)?
            );
        }
        _ => return Err("사용법은 moa-sync.exe guide 로 확인하세요.".into()),
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
