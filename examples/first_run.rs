use serde_json::json;
use std::{io::Write, time::Duration};
fn main() -> std::io::Result<()> {
    let mut result = serde_json::Map::new();
    let mut last = None::<std::time::Instant>;
    for (key, _) in contest_day::FEEDS {
        if key.starts_with("wevity") {
            if let Some(t) = last {
                std::thread::sleep(Duration::from_secs(4).saturating_sub(t.elapsed()));
            }
            last = Some(std::time::Instant::now());
        }
        match contest_day::query(key) {
            Ok(rows) => {
                println!("{key} {}", rows.len());
                result.insert(
                    key.to_string(),
                    json!({"checked":chrono::Utc::now().to_rfc3339(),"items":rows,"snapshot":true}),
                );
            }
            Err(e) => println!("{key}: {e}"),
        }
    }
    if result.is_empty() {
        return Err(std::io::Error::other("조회 가능한 공고가 없습니다"));
    }
    let mut f = std::fs::File::create_new("첫실행.json")?;
    write!(f, "{}", serde_json::Value::Object(result))?;
    f.sync_all()
}
