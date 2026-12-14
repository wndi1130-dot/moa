use chrono::{NaiveDate, TimeZone, Utc};
use contest_day::{discovered_link_ok, is_public_ip, parse, public_link};
fn now() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 12, 16, 3, 0).unwrap()
}
#[test]
fn policy_keeps_open_ended_dates_and_omits_expired() {
    let row = |id, period| {
        format!(
            r#"<tr><td>1</td><td>기술</td><td><a href="/help">도움말</a><a href="/sii/siia/selectSIIA200Detail.do?pblancId=PBLN_{id}">지원사업 {id}</a></td><td>{period}</td><td>주관 기관</td></tr>"#
        )
    };
    let doc = format!(
        "<table><tbody>{}{}{}{}{}</tbody></table>",
        row(1, "2026-12-11 ~ 2027-01-21"),
        row(2, "예산 소진시까지"),
        row(3, "2026-12-01 ~ 2026-12-12"),
        row(4, "2026-12-31"),
        row(5, "2026-12-11 ~ 예산 소진시까지")
    );
    let out = parse("bizinfo", &doc, now()).unwrap();
    assert_eq!(out.len(), 4);
    assert_eq!(out[2]["date"], "2026-12-31");
    assert_eq!(out[2]["time"], "");
    assert_eq!(out[2]["deadlineKind"], "listing");
    assert_eq!(out[3]["date"], "");
    assert_eq!(out[0]["title"], "지원사업 1");
    assert_eq!(out[0]["date"], "2027-01-21");
    assert_eq!(out[0]["startDate"], "2026-12-11");
    assert!(!out[2]["startDate"].is_string());
    assert!(!out[3]["startDate"].is_string());
    assert_eq!(out[0]["time"], "");
    assert_eq!(out[1]["date"], "");
    assert_eq!(out[1]["deadlineKind"], "unknown");
}
#[test]
fn devpost_ignores_invite_expired_bad_urls_and_preserves_source_date() {
    let doc = r#"{"hackathons":[{"title":"A","url":"https://x.devpost.com/","open_state":"open","submission_period_dates":"Dec 28, 2026 - Jan 03, 2027","themes":[{"name":"AI"}]},{"title":"B","url":"https://y.devpost.com/","open_state":"open","invite_only":true,"submission_period_dates":"Nov 1 - Dec 13, 2026"},{"title":"C","url":"https://y.devpost.com/","open_state":"closed"},{"title":"D","url":"https://evil.invalid","open_state":"open"},{"title":"E","url":"https://y.devpost.com/","open_state":"open","submission_period_dates":"Oct 1 - Nov 11, 2026"}]}"#;
    let out = parse("devpost", doc, now()).unwrap();
    assert_eq!(out.len(), 1);
    assert_eq!(out[0]["date"], "2027-01-03");
    assert_eq!(out[0]["startDate"], "2026-12-28");
    assert_eq!(out[0]["deadlineKind"], "listing");
    assert_eq!(out[0]["time"], "");
}
#[test]
fn wevity_uses_korean_date() {
    let doc = r#"<div class="ms-list"><ul class="list"><li><div class="tit"><a href="?ix=12">머신러닝 <span>특집</span></a></div><div class="day">D-2<span>접수중</span></div></li><li><div class="tit"><a href="?ix=13">끝</a></div><div class="day">D-1<span>접수마감</span></div></li></ul></div>"#;
    let out = parse("wevity", doc, now()).unwrap();
    assert_eq!(out.len(), 1);
    assert_eq!(out[0]["date"], "2026-12-15");
    assert_eq!(out[0]["title"], "머신러닝");
}
#[test]
fn yoill_duplicate_and_closed() {
    let doc = r#"<a class="yt-poster-link" href="https://yoill.com/b/"><h3>AI 해커톤 | 추가 안내</h3><time datetime="2026-12-13">12.13 01:00 마감</time></a><a class="yt-poster-link" href="https://yoill.com/c/"><h3>창업</h3><time datetime="2027-01-01">2027.01.01 18:30 마감</time></a>"#;
    let out = parse("yoill", &doc.repeat(2), now()).unwrap();
    assert_eq!(out.len(), 1);
    assert_eq!(out[0]["time"], "18:30");
}
#[test]
fn aifactory_uses_registration_not_final_deadline() {
    let doc = r#"<a href="/ko/competitions/1234"><p>참가 접수중</p><p class="line-clamp-2">새 공모전</p></a><script>{\"id\":\"1234\",\"type\":1,\"endDate\":\"2027-02-01T12:00:00.000Z\",\"participationDeadline\":\"2027-01-07T09:00:00.000Z\"}</script>"#;
    let out = parse("aifactory", doc, now()).unwrap();
    assert_eq!(out[0]["date"], "2027-01-07");
    assert_eq!(out[0]["time"], "18:00");
    assert_eq!(out[0]["deadlineKind"], "registration");
    assert!(
        parse("aifactory", &doc.replace("참가 접수중", "접수 마감"), now())
            .unwrap()
            .is_empty()
    );
}
#[test]
fn daker_only_unseen_events() {
    let doc = "<loc>https://daker.ai/public/hackathons/dacon-human-in-the-loop-2026</loc><loc>https://daker.ai/public/hackathons/new-event</loc><loc>https://daker.ai/public/hackathons/new-event/posts</loc>";
    let out = parse("daker", doc, now()).unwrap();
    assert_eq!(out.len(), 1);
    assert_eq!(out[0]["date"], "");
}
#[test]
fn no_fake_success() {
    for k in [
        "aifactory",
        "daker",
        "devpost",
        "wevity",
        "yoill",
        "hackable",
        "contestkoreaIT",
        "devfolio",
        "evalai",
        "unknown",
    ] {
        assert!(parse(k, "<html>unavailable</html>", now()).is_err());
    }
    for v in [
        "javascript:a",
        "https://evil.com",
        "https://devpost.com.evil/",
        "https://evil@devpost.com/",
        "http://devpost.com",
        "https://devpost.com\\@evil.org/",
    ] {
        assert!(!public_link(v), "{v}");
    }
    assert!(public_link("https://test.devpost.com/"));
    assert!(public_link("https://hackable.co.kr/project/ai-hackathon/1"));
    assert!(public_link("https://hacknorth.devfolio.co/"));
    for bad in [
        "https://127.0.0.1/x",
        "https://localhost/x",
        "https://evil.invalid/x",
        "https://a.local/x",
        "http://good.kr/x",
    ] {
        assert!(!discovered_link_ok(bad), "{bad}");
    }
    assert!(discovered_link_ok("https://smartcity-ai.kr/"));
    assert!(NaiveDate::from_ymd_opt(2027, 2, 29).is_none());
}

#[test]
fn hackable_parses_dday_and_prize_and_drops_promo_noise() {
    let doc = r#"<ul>
      <li><h3><a href="/project/ai-hackathon/1745-cheonan-ai">천안시 대학생 AI 해커톤</a></h3><p>D-19</p><span>시상규모</span><span>300만원</span></li>
      <li><h3><a href="/project/ai-hackathon/1800-kt-promo">KT알파 쇼핑 방송 참여기업 모집 공고</a></h3><p>D-5</p></li>
    </ul>"#;
    let out = parse("hackable", doc, now()).unwrap();
    assert_eq!(out.len(), 1);
    assert_eq!(out[0]["title"], "천안시 대학생 AI 해커톤");
    assert_eq!(out[0]["date"], "2027-01-01");
    assert_eq!(out[0]["category"], "hackathon");
    assert_eq!(out[0]["eligibility"], "대학생 · 대학(원)생");
}

#[test]
fn contestkorea_handles_rollover_year_eligibility_and_stages() {
    let doc = r#"<div class="list_style_2"><ul>
      <li>
        <div class="title"><a href="view.php?int_gbn=1&Txt_bcode=030310001&str_no=202612090031"><span class="category">학문•과학•IT</span><span class="txt">[데이콘] 2027 국민연금 학술 논문 경진대회</span></a></div>
        <ul class="host"><li class="icon_1"><strong>주최</strong> . 국민연금</li><li class="icon_2"><strong>대상</strong> . 대학생 , 대학원생 </li></ul>
        <div class="date"><span class="step-1"><em>접수</em> 12.14~01.24</span><span class="step-2"><em>심사</em> 01.25~02.10</span><span class="step-3"><em>발표</em> 02.26</span></div>
        <div class="d-day"><span class="day">D-42</span><span class="condition">접수중</span></div>
      </li>
      <li>
        <div class="title"><a href="view.php?int_gbn=1&Txt_bcode=030310001&str_no=1"><span class="txt">지난 공모</span></a></div>
        <div class="d-day"><span class="day">마감</span><span class="condition">마감</span></div>
      </li>
    </ul></div>"#;
    let out = parse("contestkoreaIT", doc, now()).unwrap();
    assert_eq!(out.len(), 1);
    assert_eq!(out[0]["startDate"], "2026-12-14");
    assert_eq!(out[0]["date"], "2027-01-24");
    assert_eq!(out[0]["announcement"], "2027-02-26");
    assert_eq!(out[0]["eligibility"], "대학생 · 대학원생");
    assert_eq!(out[0]["category"], "paper");
}

#[test]
fn devevent_keeps_contests_with_remote_and_onsite_place_only() {
    let md = "## `27년 01월`\n- __[월간 해커톤: HUMAN IN THE LOOP](https://daker.ai/public/hackathons/dacon-hil)__\n  - 분류: `온라인`, `무료`, `대회`, `AI`\n  - 주최: 데이콘(DACON)\n  - 접수: 12. 02(수) 10:00 ~ 01. 04(월) 10:00\n- __[오프라인 AI 세미나](https://example.org/seminar)__\n  - 분류: `오프라인(서울 강남구)`, `무료`, `세미나`\n  - 접수: 12. 20(일) ~ 12. 22(화)\n- __[서울대 ANCHOR 드론 챌린지](https://anchor.snu.ac.kr/drone)__\n  - 분류: `오프라인(서울 관악구)`, `무료`, `대회`, `AI`\n  - 접수: 11. 30(월) ~ 12. 20(일) 23:59\n";
    let out = parse("devevent", md, now()).unwrap();
    assert_eq!(out.len(), 2);
    assert_eq!(out[0]["startDate"], "2026-12-02");
    assert_eq!(out[0]["date"], "2027-01-04");
    assert_eq!(out[0]["time"], "10:00");
    assert_eq!(out[0]["attendance"], "remote");
    assert_eq!(out[1]["attendance"], "onsite");
    assert_eq!(out[1]["place"], "서울 관악구");
    assert_eq!(out[1]["date"], "2026-12-20");
}

#[test]
fn global_feeds_devfolio_evalai_hackclub_and_devpost_modes() {
    let df = r#"<script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"dehydratedState":{"queries":[{"state":{"data":{"open_hackathons":[{"name":"Polar Hack","slug":"polar-hack","is_online":false,"city":"Seoul","country":"South Korea","starts_at":"2026-12-20T00:00:00Z","ends_at":"2026-12-22T14:59:00Z","settings":{"students_only":true,"reg_starts_at":"2026-12-10T00:00:00Z"},"themes":[{"theme":{"name":"AI"}}]}]}}}]}}}}</script>"#;
    let dfo = parse("devfolio", df, now()).unwrap();
    assert_eq!(dfo.len(), 1);
    assert_eq!(dfo[0]["link"], "https://polar-hack.devfolio.co/");
    assert_eq!(dfo[0]["attendance"], "onsite");
    assert_eq!(dfo[0]["place"], "Seoul, South Korea");
    assert_eq!(dfo[0]["date"], "2026-12-22");
    assert_eq!(dfo[0]["time"], "23:59");
    assert_eq!(dfo[0]["global"], true);

    let ev = r#"{"results":[{"id":2742,"title":"CVPR 2027 Benchmark","is_active":true,"start_date":"2026-12-01T00:00:00Z","end_date":"2027-01-16T04:59:00Z","list_tags":["vision"]},{"id":2672,"title":"Evergreen Benchmark","is_active":true,"start_date":"2026-01-01T00:00:00Z","end_date":"2099-06-01T00:00:00Z"}]}"#;
    let evo = parse("evalai", ev, now()).unwrap();
    assert_eq!(evo.len(), 2);
    assert_eq!(evo[0]["category"], "paper");
    assert_eq!(evo[0]["date"], "2027-01-16");
    assert_eq!(evo[1]["date"], "");

    let hc = r#"[{"name":"Student Tokyo Hack","website":"https://tokyohacks.org","start":"2027-01-10T00:00:00Z","end":"2027-01-11T08:00:00Z","virtual":false,"hybrid":true,"city":"Tokyo","country":"Japan"},{"name":"Offline Seoul Hack","website":"https://seoulhack.org","start":"2027-01-10T00:00:00Z","end":"2027-01-11T08:00:00Z","virtual":false,"hybrid":false,"city":"","country":""}]"#;
    let hco = parse("hackclub", hc, now()).unwrap();
    assert_eq!(hco.len(), 2);
    assert_eq!(hco[0]["attendance"], "hybrid");
    assert_eq!(hco[0]["place"], "Tokyo, Japan");
    assert_eq!(hco[0]["eligibility"], "학생 대상 · 글로벌");
    assert_eq!(hco[1]["attendance"], "onsite");
    assert_eq!(hco[1]["info"], "학생 해커톤 · 오프라인(장소 공고 확인)");

    // B13: attribute order variations on __NEXT_DATA__
    let df_reordered = r#"<script type="application/json" id="__NEXT_DATA__">{"props":{"pageProps":{"open_hackathons":[{"name":"Attr Order Hack","slug":"attr-hack","is_online":true,"starts_at":"2026-12-20T00:00:00Z","ends_at":"2026-12-22T14:59:00Z","settings":{},"themes":[]}]}}}</script>"#;
    let dfr = parse("devfolio", df_reordered, now()).unwrap();
    assert_eq!(dfr.len(), 1);
    assert_eq!(dfr[0]["title"], "Attr Order Hack");
}

#[test]
fn public_ip_and_promo_filter_invariants() {
    use std::net::IpAddr;
    for bad in [
        "127.0.0.1",
        "10.0.0.1",
        "172.16.5.1",
        "192.168.1.1",
        "100.64.0.1",
        "169.254.169.254",
        "198.18.0.1",
        "0.0.0.1",
        "::1",
        "fc00::1",
        "fe80::1",
        "::ffff:127.0.0.1",
        "::ffff:10.0.0.1",
    ] {
        assert!(
            !is_public_ip(bad.parse::<IpAddr>().unwrap()),
            "{bad} must be blocked"
        );
    }
    for good in ["8.8.8.8", "1.1.1.1", "2606:4700:4700::1111"] {
        assert!(
            is_public_ip(good.parse::<IpAddr>().unwrap()),
            "{good} must be allowed"
        );
    }
    let hk = r#"<ul>
      <li><h3><a href="/project/ai-hackathon/1800-kt-promo">KT알파 쇼핑 방송 참여기업 모집 공고</a></h3><p>D-5</p></li>
      <li><h3><a href="/project/ai-hackathon/1801-kt-hack">KT알파 AI 해커톤</a></h3><p>D-5</p><span>시상규모</span><span>100만원</span></li>
    </ul>"#;
    let out = parse("hackable", hk, now()).unwrap();
    assert_eq!(out.len(), 1);
    assert_eq!(out[0]["title"], "KT알파 AI 해커톤");
}

#[test]
fn parses_linkareer_campuspick_thinkgood_and_allcon_feeds() {
    use contest_day::{FEEDS, public_link};
    for key in ["linkareer", "campuspick", "thinkgood", "allcon"] {
        assert!(FEEDS.iter().any(|(k, _)| *k == key), "missing feed {key}");
    }
    assert!(public_link("https://linkareer.com/activity/370835"));
    assert!(public_link(
        "https://www.campuspick.com/contest/view?id=37334"
    ));
    assert!(public_link(
        "https://www.thinkcontest.com/thinkgood/user/contest/view.do?contest_pk=113592"
    ));
    assert!(public_link("https://www.all-con.co.kr/hit/contest/4688"));

    let lr = r#"<script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"list":[{"__typename":"Activity","id":"370900","title":"AI 서비스 개발 해커톤","organizationName":"한국지능정보사회진흥원","recruitStartAt":1796569200000,"recruitCloseAt":1797778799000},{"__typename":"Activity","id":"370901","title":"공식 인스타그램 팔로우 이벤트","organizationName":"모두","recruitCloseAt":1797778799000}]}}}</script>"#;
    let lro = parse("linkareer", lr, now()).unwrap();
    assert_eq!(lro.len(), 1);
    assert_eq!(lro[0]["title"], "AI 서비스 개발 해커톤");
    assert_eq!(lro[0]["category"], "hackathon");

    let cp = r#"{"status":"success","result":{"activities":[{"id":37334,"title":"2026 대학생 AI 챌린지","endDate":"2026-12-20","company":"모아랩","region":"null"},{"id":37335,"title":"창원 로컬 해커톤","endDate":"2026-12-21","company":"창원시","region":"경남 창원"}]}}"#;
    let cpo = parse("campuspick", cp, now()).unwrap();
    assert_eq!(cpo.len(), 2);
    assert_eq!(cpo[0]["eligibility"], "대학생 · 20대");
    assert_eq!(cpo[1]["attendance"], "onsite");
    assert_eq!(cpo[1]["place"], "경남 창원");

    let tg = r#"{"listJsonData":[{"contest_pk":113592,"program_nm":"전국 대학생   소프트웨어 공모전","accept_dt":"2026-12-10 00:00:00.0","finish_dt":"2027-01-15 18:00:00.0","process_nm":"접수중","enter_qualified_nm":"대학생, 대학원생, 기타","host_company":"과학기술정보통신부","contest_field_nm":"IT/SW","prize_money":"1000만원"},{"contest_pk":113593,"program_nm":"종료된 공고","finish_dt":"2027-01-15 18:00:00.0","process_nm":"마감"}]}"#;
    let tgo = parse("thinkgood", tg, now()).unwrap();
    assert_eq!(tgo.len(), 1);
    assert_eq!(tgo[0]["title"], "전국 대학생 소프트웨어 공모전");
    assert_eq!(tgo[0]["date"], "2027-01-15");
    assert_eq!(tgo[0]["time"], "18:00");
    assert_eq!(tgo[0]["eligibility"], "대학생 · 대학원생");

    let ac = r#"{"rows":[{"cl_srl":"4688","cl_cate":"<span class='badge cl_cate'>과학·공학·학술</span><span class='badge cl_cate'>대학생</span>","cl_status":"<span class='badge'>접수중</span>","cl_title":"<a href='/hit/contest/4688?page=1'>서울대 &#034;자율드론&#034; 챌린지</a>","cl_date":"26.12.01~26.12.24","cl_host":"서울대 ANCHOR"},{"cl_srl":"546067","cl_cate":"<span class='badge cl_cate'>IT</span><span class='badge cl_cate'>제한없음</span>","cl_status":"<span class='badge'>접수중</span>","cl_title":"<a href='/view/contest/546067?page=1'>전국 AI 아이디어 공모전</a>","cl_date":"26.12.05~26.12.28","cl_host":"과기부"},{"cl_cate":"","cl_status":"마감","cl_title":"<a href='/hit/contest/4600'>끝난 공고</a>","cl_date":"26.11.01~26.12.01","cl_host":"모두"}]}"#;
    let aco = parse("allcon", ac, now()).unwrap();
    assert_eq!(aco.len(), 2);
    assert_eq!(aco[0]["title"], "서울대 \"자율드론\" 챌린지");
    assert_eq!(
        aco[0]["link"],
        "https://www.all-con.co.kr/view/contest/4688"
    );
    assert_eq!(aco[0]["date"], "2026-12-24");
    assert_eq!(aco[0]["eligibility"], "대학생");
    assert_eq!(
        aco[1]["link"],
        "https://www.all-con.co.kr/view/contest/546067"
    );
}
