use contest_day::{contract, detail_extract, feed_cache, journal};
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn contract_stages_cover_and_gate_journal_validation() {
    let info = contract::contract_json();
    let stages = info["stages"].as_array().expect("stages array");
    assert_eq!(stages.len(), contract::ALLOWED_STAGES.len());
    let dir = std::env::temp_dir().join(format!(
        "moa-inv-stage-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    assert!(
        journal::record_checked(
            &dir,
            json!({"title":"계약 시험 대회","stage":"존재하지않는단계","deadline":"2027-02-01"}),
            false
        )
        .is_err()
    );
    let ok = journal::record_checked(
        &dir,
        json!({"title":"계약 시험 대회","stage":contract::ALLOWED_STAGES[0],"deadline":"2027-02-01"}),
        false,
    )
    .unwrap();
    assert_eq!(ok["valid"], true);
    assert_eq!(ok["dryRun"], true);
    assert_eq!(ok["action"], "create");
    assert!(ok["bytes"].as_u64().unwrap_or(0) > 10);
    assert!(
        !dir.join("records.json").exists(),
        "dry-run must not write disk"
    );
}

#[test]
fn deterministic_extractor_handles_non_ascii_dates_and_korean_blocks() {
    let html_non_ascii = r#"<html><head><script type="application/ld+json">{"@type":"Event","startDate":"추후공지","endDate":"추후공지 🎉"}</script></head><body><main><p>게시일 2026.12.14</p><p>접수기간 2026.12.01 09:00 ~ 2026.12.23 18:00</p><p>결과 발표 2027.01.20</p></main></body></html>"#;
    let out = detail_extract::extract_deterministic(
        "https://example.kr/contest/1",
        "비정형 날짜 회귀",
        html_non_ascii,
    );
    assert_eq!(out["startDate"], "2026-12-01");
    assert_eq!(out["deadline"], "2026-12-23");
    assert_eq!(out["time"], "18:00");
    assert_eq!(out["announcement"], "2027-01-20");

    let html_conflict = r#"<html><head><script type="application/ld+json">{"@type":"Event","endDate":"2026-12-30"}</script></head><body><main><p>접수 마감 2026.12.25</p></main></body></html>"#;
    let out_conflict = detail_extract::extract_deterministic(
        "https://example.kr/contest/conflict",
        "불일치",
        html_conflict,
    );
    assert_eq!(out_conflict["deadline"], "2026-12-25");
    assert_eq!(out_conflict["confidence"], "medium");
}

#[test]
fn deterministic_extractor_parses_structured_dates_and_korean_notices() {
    let html_ai = r#"<html><head><meta name="description" content="총 상금 5000만원 AI 챌린지"></head><body><main>참가자격: 대학생 및 일반인 누구나 | 접수기간: 2026. 12. 14.(월) ~ 2027. 1. 5.(화) 18:00 | 결과 발표: 2027.01.20</main><script>{"participationDeadline":"2027-01-05T09:00:00.000Z","startDate":"2026-12-14T00:00:00.000Z"}</script></body></html>"#;
    let out = detail_extract::extract_deterministic(
        "https://aifactory.space/ko/competitions/9999",
        "AI 챌린지",
        html_ai,
    );
    assert_eq!(out["startDate"], "2026-12-14");
    assert_eq!(out["deadline"], "2027-01-05");
    assert_eq!(out["time"], "18:00");
    assert_eq!(out["announcement"], "2027-01-20");
    assert_eq!(out["confidence"], "high");
    assert!(!out["evidence"].as_array().unwrap().is_empty());

    let html_ld = r#"<html><head><script type="application/ld+json">{"@type":"Event","startDate":"2026-12-10T00:00:00Z","endDate":"2026-12-23T05:00:00+09:00"}</script></head><body><main>Open to all builders</main></body></html>"#;
    let out2 = detail_extract::extract_deterministic(
        "https://sample.devpost.com/rules",
        "Devpost Sample",
        html_ld,
    );
    assert_eq!(out2["deadline"], "2026-12-23");
    assert_eq!(out2["time"], "05:00");
}

#[test]
fn search_fallback_returns_sorted_valid_items() {
    let items = feed_cache::search_cached_or_snapshot("", 8);
    assert!(!items.is_empty());
    assert!(items.len() <= 8);
    for w in items.windows(2) {
        let a = w[0]["date"].as_str().unwrap_or("");
        let b = w[1]["date"].as_str().unwrap_or("");
        if !a.is_empty() && !b.is_empty() {
            assert!(a <= b);
        }
    }
}

#[test]
fn multiline_and_spa_json_extractors_recover_details() {
    let html_multi = r#"<html><body><header><span>참가대상</span><span>주최.주관</span></header><div class="cd-area"><ul><li>참가대상</li><li>개인</li><li>접수 마감 2027.01.10</li><li>발표 심사 2027.01.20</li><li>시상규모</li><li>총 상금 3,000만원</li></ul></div></body></html>"#;
    let out_m = detail_extract::extract_deterministic(
        "https://www.contestkorea.com/sub/view.php?int_gbn=1",
        "다중줄 테스트",
        html_multi,
    );
    assert!(out_m["eligibility"].as_str().unwrap_or("").contains("개인"));
    assert_eq!(out_m["announcement"], "");
    assert!(out_m["reward"].as_str().unwrap_or("").contains("3,000만원"));

    let lr_apollo = r#"<html><body><script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"__APOLLO_STATE__":{"Activity:111":{"title":"Other Contest","target":"고등학생 전용"},"Activity:222":{"title":"Target Contest","target":"참가자격: 대학생 누구나"}}}}}</script></body></html>"#;
    let lr_txt =
        detail_extract::fast_excerpt_for_url("https://linkareer.com/activity/222", lr_apollo, 4000);
    assert!(lr_txt.contains("Target Contest"));
    assert!(!lr_txt.contains("Other Contest"));

    let evalai_json = r#"{"title":"Sample Vision Challenge","short_description":"Remote benchmark","start_date":"2026-12-01T00:00:00Z","end_date":"2027-01-15T14:59:59Z","remote_evaluation":true,"has_prize":true,"max_team_members":4,"description":"<p>Build a multimodal model.</p>","terms_and_conditions":"<p>Eligibility</p><p>Open to university students worldwide.</p>","evaluation_details":"<p>F1 macro score</p>","submission_guidelines":""}"#;
    let ev_txt = detail_extract::fast_excerpt_for_url(
        "https://eval.ai/api/challenges/challenge/2742/",
        evalai_json,
        4000,
    );
    assert!(ev_txt.contains("Sample Vision Challenge"));
    assert!(ev_txt.contains("multimodal model"));
    let ev_det = detail_extract::extract_deterministic(
        "https://eval.ai/api/challenges/challenge/2742/",
        "Sample Vision Challenge",
        evalai_json,
    );
    assert_eq!(ev_det["deadline"], "2027-01-15");
    assert_eq!(ev_det["time"], "23:59");
    assert_eq!(ev_det["attendance"], "remote");
    assert!(
        ev_det["eligibility"]
            .as_str()
            .unwrap_or("")
            .contains("university students")
    );

    let devfolio_html = r#"<html><body><main></main><script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"aggregatePrizeValue":5000,"aggregatePrizeCurrency":"USD","hackathon":{"name":"Buildathon X","tagline":"AI Agents","is_online":true,"team_min":1,"team_max":4,"starts_at":"2026-12-10T00:00:00Z","ends_at":"2026-12-20T14:59:00Z","desc":"Solve real problems."}}}}</script></body></html>"#;
    let df_txt =
        detail_extract::fast_excerpt_for_url("https://buildx.devfolio.co/", devfolio_html, 4000);
    assert!(df_txt.contains("Buildathon X"));
    assert!(df_txt.contains("Solve real problems."));
    let df_det = detail_extract::extract_deterministic(
        "https://buildx.devfolio.co/",
        "Buildathon X",
        devfolio_html,
    );
    assert_eq!(df_det["startDate"], "2026-12-10");
    assert_eq!(df_det["deadline"], "2026-12-20");
    assert_eq!(df_det["reward"], "USD 5000");

    let af_rsc = r#"<html><head><meta name="description" content="총 상금 1000만원"></head><body><main><div aria-busy="true"></div></main><script>self.__next_f.push([1,"77:[\"$\",\"div\",null,{\"children\":[\"참가 대상: 전국 대학생 및 대학원생\",\"접수 마감: 2026.12.30 18:00\"]}]\n"])</script></body></html>"#;
    let af_txt = detail_extract::fast_excerpt_for_url(
        "https://aifactory.space/ko/competitions/9326",
        af_rsc,
        4000,
    );
    assert!(af_txt.contains("전국 대학생"));
}
