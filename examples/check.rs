fn main() {
    for (k, _) in contest_day::FEEDS {
        match contest_day::query(k) {
            Ok(rows) => println!(
                "{} {} {}",
                k,
                rows.len(),
                rows.iter()
                    .map(|r| format!(
                        "{} {}",
                        r["date"].as_str().unwrap_or(""),
                        r["title"].as_str().unwrap_or("")
                    ))
                    .take(5)
                    .collect::<Vec<_>>()
                    .join(" / ")
            ),
            Err(e) => println!("{k} 오류 {e}"),
        }
    }
}
