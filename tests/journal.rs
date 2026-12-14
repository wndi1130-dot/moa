use contest_day::journal::{guidance, list, record};
use serde_json::json;
#[test]
fn preserves_edits_and_keeps_one_record() {
    let dir = std::env::temp_dir().join(format!(
        "모아 기록 시험 {}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    ));
    let row = json!({"title":"테스트 공모전","deadline":"2027-03-01","time":"19:00","announcement":"2027-03-18"});
    let one = record(&dir, row.clone()).unwrap();
    assert_eq!(one, record(&dir, row).unwrap());
    let two = record(
        &dir,
        json!({"title":"테스트 공모전","stage":"미선정","lesson":"검증 사례 추가","id":one["id"],"revision":one["revision"]}),
    )
    .unwrap();
    assert_eq!(two["announcement"], "2027-03-18");
    assert_eq!(two["time"], "19:00");
    assert_eq!(list(&dir).unwrap().len(), 1);
    assert!(
        record(
            &dir,
            json!({"title":"테스트 공모전","revision":one["revision"],"stage":"수상"})
        )
        .is_err()
    );
    for bad in [
        json!({"title":"테스트 공모전","stage":"준비 중"}),
        json!({"title":"테스트 공모전","id":two["id"],"stage":"준비 중"}),
        json!({"title":"테스트 공모전","revision":two["revision"],"stage":"준비 중"}),
        json!({"title":"테스트 공모전","id":two["id"],"revision":one["revision"],"stage":"준비 중"}),
    ] {
        assert!(record(&dir, bad).is_err())
    }
    assert_eq!(two["lesson"], "검증 사례 추가");
    for bad in [
        json!({"title":" "}),
        json!({"title":"가","deadline":"2027-02-29"}),
        json!({"title":"가","time":"09:30"}),
        json!({"title":"가","url":"javascript:a"}),
        json!({"title":"가","unknown":true}),
    ] {
        assert!(record(&dir, bad).is_err())
    }
    assert_eq!(list(&dir).unwrap(), vec![two]);
    let link = "https://example.org/annual";
    let row = record(&dir, json!({"title":"대회 2026","url":link,"stage":"수상"})).unwrap();
    assert!(record(&dir, json!({"title":"대회 2027","url":link})).is_err());
    assert_eq!(list(&dir).unwrap()[1], row);
    let lock = std::fs::File::open(dir.join("write.lock")).unwrap();
    lock.lock().unwrap();
    assert!(record(&dir, json!({"title":"동시 작업"})).is_err());
    drop(lock);
    assert_eq!(list(&dir).unwrap().len(), 2);
    let broken = dir.join("손상");
    std::fs::create_dir_all(&broken).unwrap();
    let file = broken.join("records.json");
    std::fs::write(&file, b"[?").unwrap();
    assert!(record(&broken, json!({"title":"복구"})).is_err());
    assert_eq!(std::fs::read(file).unwrap(), b"[?");
    println!("모아 시험 경로 {}", dir.display());
}
#[test]
fn hooks_are_scoped_and_do_not_echo_prompts() {
    for (host, key) in [
        ("claude", "prompt"),
        ("antigravity", "lastUserInput"),
        ("codex", "prompt"),
    ] {
        for prompt in [
            "이 공모전 하자 비공개문구",
            "모아에서 가져온 해커톤 신청해 보자",
            "공모전 결과 나왔어",
        ] {
            let result = guidance(host, &json!({key:prompt})).to_string();
            assert!(result.contains("moa-sync"));
            assert!(!result.contains("비공개문구"));
        }
        assert_eq!(guidance(host, &json!({key:"점심 먹자"})), json!({}));
    }
}
