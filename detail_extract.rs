//! 공고 원문 HTML에서 LLM 호출 없이 1~3ms 내 정형 일정·자격·상금·원문 근거를 결정론적으로 추출한다.
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, Utc};
use scraper::{ElementRef, Html, Selector};
use serde_json::{Value, json};
use std::{sync::OnceLock, time::Instant};

fn scope_sel() -> &'static Selector {
    static S: OnceLock<Selector> = OnceLock::new();
    S.get_or_init(|| {
        Selector::parse(
            "main, article, #content, #contents, .contest-detail, .challenge-description, .view_cont, .view-cont, #challenge-description, #challenge-overview, .detail_cont, .cd-area, #viewContents, .comm-desc, .contest_view, .board-view, .info_list, .board_body",
        )
        .expect("고정 선택자")
    })
}

fn ld_sel() -> &'static Selector {
    static S: OnceLock<Selector> = OnceLock::new();
    S.get_or_init(|| Selector::parse("script[type='application/ld+json']").expect("고정 선택자"))
}

fn next_data_sel() -> &'static Selector {
    static S: OnceLock<Selector> = OnceLock::new();
    S.get_or_init(|| Selector::parse("script#__NEXT_DATA__").expect("고정 선택자"))
}

fn meta_sel() -> &'static Selector {
    static S: OnceLock<Selector> = OnceLock::new();
    S.get_or_init(|| {
        Selector::parse("meta[name='description'], meta[property='og:description']")
            .expect("고정 선택자")
    })
}

fn kst() -> FixedOffset {
    FixedOffset::east_opt(9 * 3600).expect("KST")
}

fn skip_tag(name: &str) -> bool {
    matches!(
        name,
        "script"
            | "style"
            | "nav"
            | "footer"
            | "header"
            | "noscript"
            | "svg"
            | "form"
            | "template"
            | "head"
    )
}

fn block_tag(name: &str) -> bool {
    matches!(
        name,
        "p" | "div"
            | "li"
            | "tr"
            | "br"
            | "dt"
            | "dd"
            | "section"
            | "article"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "th"
            | "td"
    )
}

fn push_nl(out: &mut String, limit: usize) {
    if !out.is_empty() && !out.ends_with('\n') && out.len() < limit {
        out.push('\n');
    }
}

fn collect_text_dfs(el: ElementRef, out: &mut String, limit: usize, depth: usize) {
    if out.len() >= limit || depth >= 64 {
        return;
    }
    let val = el.value();
    if skip_tag(val.name()) || val.attr("hidden").is_some() {
        return;
    }
    let is_block = block_tag(val.name());
    if is_block {
        push_nl(out, limit);
    }
    for child in el.children() {
        if out.len() >= limit {
            return;
        }
        if let Some(txt) = child.value().as_text() {
            for word in txt.split_whitespace() {
                if out.len() + word.len() + 1 > limit {
                    return;
                }
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push(' ');
                }
                out.push_str(word);
            }
        } else if let Some(sub) = ElementRef::wrap(child) {
            collect_text_dfs(sub, out, limit, depth + 1);
        }
    }
    if is_block {
        push_nl(out, limit);
    }
}

/// 단일 DFS로 숨김/스크립트 태그를 건너뛰며 본문 텍스트를 빠르게 추출한다.
pub fn fast_excerpt(raw: &str, max_bytes: usize) -> String {
    let dom = Html::parse_document(raw);
    fast_excerpt_dom(&dom, max_bytes)
}

fn fast_excerpt_dom(dom: &Html, max_bytes: usize) -> String {
    let mut best = String::new();
    for scope in dom.select(scope_sel()) {
        let mut cand = String::with_capacity(max_bytes.min(9200));
        collect_text_dfs(scope, &mut cand, max_bytes, 0);
        if cand.trim().chars().count() > best.trim().chars().count() {
            best = cand;
            if best.trim().chars().count() >= 180 {
                break;
            }
        }
    }
    if best.trim().chars().count() < 40 {
        let mut root_text = String::with_capacity(max_bytes.min(9200));
        collect_text_dfs(dom.root_element(), &mut root_text, max_bytes, 0);
        if root_text.trim().chars().count() > best.trim().chars().count() {
            best = root_text;
        }
    }
    best
}

fn push_line(out: &mut String, line: &str, max_bytes: usize) {
    let clean = line.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.is_empty() || out.len() + clean.len() + 1 > max_bytes {
        return;
    }
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str(&clean);
}

fn collect_next_f_strings(v: &Value, lines: &mut Vec<String>, depth: usize) {
    if depth > 24 || lines.len() >= 120 {
        return;
    }
    match v {
        Value::String(s) => {
            let t = s.trim();
            if t.chars().count() >= 4
                && !t.starts_with('/')
                && !t.starts_with('$')
                && !t.starts_with("http")
                && !t.contains("font-")
                && !t.contains("text-gray")
                && !t.contains("className")
                && !t.contains("px-")
                && !t.contains("bg-")
                && !matches!(
                    t,
                    "p" | "li"
                        | "ul"
                        | "ol"
                        | "div"
                        | "span"
                        | "strong"
                        | "h2"
                        | "h3"
                        | "h4"
                        | "br"
                        | "a"
                        | "table"
                        | "tr"
                        | "td"
                        | "th"
                )
            {
                lines.push(t.to_string());
            }
        }
        Value::Array(arr) => {
            // React Flight HTML node: ["$", tag, key, { children: ... }]
            let skip_tag_node = arr.first().and_then(|x| x.as_str()) == Some("$")
                && matches!(
                    arr.get(1).and_then(|x| x.as_str()),
                    Some("style" | "script" | "svg" | "path")
                );
            if skip_tag_node {
                return;
            }
            for item in arr {
                collect_next_f_strings(item, lines, depth + 1);
            }
        }
        Value::Object(map) => {
            if let Some(ch) = map.get("children") {
                collect_next_f_strings(ch, lines, depth + 1);
            }
        }
        _ => {}
    }
}

fn extract_aifactory_rsc(dom: &Html, raw: &str, max_bytes: usize) -> String {
    let mut out = String::new();
    for m in dom.select(meta_sel()) {
        if let Some(c) = m.value().attr("content") {
            push_line(&mut out, c, max_bytes);
        }
    }
    let mut lines = Vec::new();
    let mut rest = raw;
    let needle = "self.__next_f.push([1,\"";
    while let Some(pos) = rest.find(needle) {
        let after = &rest[pos + needle.len()..];
        // Find matching unescaped closing quote before "])"
        let bytes = after.as_bytes();
        let mut end = None;
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'\\' {
                i += 2;
                continue;
            }
            if bytes[i] == b'"' {
                end = Some(i);
                break;
            }
            i += 1;
        }
        let Some(e) = end else {
            break;
        };
        let escaped = format!("\"{}\"", &after[..e]);
        if let Ok(decoded) = serde_json::from_str::<String>(&escaped) {
            for line in decoded.lines() {
                if let Some((_, rhs)) = line.split_once(':')
                    && rhs.trim_start().starts_with('[')
                    && let Ok(val) = serde_json::from_str::<Value>(rhs.trim())
                {
                    collect_next_f_strings(&val, &mut lines, 0);
                }
            }
        }
        rest = &after[e + 1..];
    }
    for ln in lines {
        if !out.contains(&ln) {
            push_line(&mut out, &ln, max_bytes);
        }
    }
    out
}

fn parse_evalai_json(raw: &str, max_bytes: usize) -> Option<(Value, String)> {
    let v: Value = serde_json::from_str(raw.trim()).ok()?;
    let obj = v.as_object()?;
    if !obj.contains_key("title") && !obj.contains_key("evaluation_details") {
        return None;
    }
    let mut out = String::new();
    if let Some(t) = obj.get("title").and_then(|x| x.as_str()) {
        push_line(&mut out, t, max_bytes);
    }
    if let Some(sd) = obj.get("short_description").and_then(|x| x.as_str()) {
        push_line(&mut out, sd, max_bytes);
    }
    if let Some(s) = obj.get("start_date").and_then(|x| x.as_str())
        && let Some(e) = obj.get("end_date").and_then(|x| x.as_str())
        && let Some((sd, _)) = parse_iso_kst(s)
        && let Some((ed, et)) = parse_iso_kst(e)
    {
        let tail = if et.is_empty() {
            ed
        } else {
            format!("{ed} {et}")
        };
        push_line(&mut out, &format!("접수기간: {sd} ~ {tail}"), max_bytes);
    }
    if let Some(remote) = obj.get("remote_evaluation").and_then(|x| x.as_bool()) {
        push_line(
            &mut out,
            if remote {
                "참가 방식: 온라인"
            } else {
                "참가 방식: 현장 확인 필요"
            },
            max_bytes,
        );
    }
    for (label, key) in [
        ("Overview", "description"),
        ("Eligibility:", "terms_and_conditions"),
        ("Evaluation", "evaluation_details"),
        ("Guidelines", "submission_guidelines"),
    ] {
        if let Some(html) = obj.get(key).and_then(|x| x.as_str())
            && !html.trim().is_empty()
        {
            push_line(&mut out, label, max_bytes);
            let txt = fast_excerpt(html, max_bytes.saturating_sub(out.len()));
            for l in txt.lines() {
                push_line(&mut out, l, max_bytes);
            }
        }
    }
    Some((v, out))
}

fn extract_devfolio_next(next_val: &Value, max_bytes: usize) -> Option<(Value, String)> {
    let props = next_val.get("props")?.get("pageProps")?;
    let hack = props.get("hackathon")?.as_object()?;
    let mut out = String::new();
    if let Some(name) = hack.get("name").and_then(|x| x.as_str()) {
        push_line(&mut out, name, max_bytes);
    }
    if let Some(tag) = hack.get("tagline").and_then(|x| x.as_str()) {
        push_line(&mut out, tag, max_bytes);
    }
    if let Some(online) = hack.get("is_online").and_then(|x| x.as_bool()) {
        let hybrid = hack
            .get("settings")
            .and_then(|s| s.get("is_hybrid"))
            .and_then(|x| x.as_bool())
            .unwrap_or(false);
        let mode = if hybrid {
            "온라인 · 오프라인 병행"
        } else if online {
            "온라인"
        } else {
            let city = hack.get("city").and_then(|x| x.as_str()).unwrap_or("");
            let country = hack.get("country").and_then(|x| x.as_str()).unwrap_or("");
            if !city.is_empty() || !country.is_empty() {
                push_line(&mut out, &format!("오프라인 {city} {country}"), max_bytes);
            }
            "오프라인"
        };
        push_line(&mut out, mode, max_bytes);
    }
    if let Some(tmin) = hack.get("team_min").and_then(|x| x.as_u64())
        && let Some(tmax) = hack.get("team_max").and_then(|x| x.as_u64())
    {
        push_line(
            &mut out,
            &format!("Eligibility team size {tmin}~{tmax}"),
            max_bytes,
        );
    }
    if let Some(val) = props.get("aggregatePrizeValue").and_then(|x| x.as_f64())
        && val > 0.0
    {
        let cur = props
            .get("aggregatePrizeCurrency")
            .and_then(|x| x.as_str())
            .unwrap_or("USD");
        push_line(
            &mut out,
            &format!("총상금: {cur} {}", val as u64),
            max_bytes,
        );
    }
    if let Some(desc) = hack.get("desc").and_then(|x| x.as_str()) {
        for l in desc.lines() {
            push_line(&mut out, l, max_bytes);
        }
    }
    Some((next_val.clone(), out))
}

fn extract_linkareer_next(url: &str, next_val: &Value, max_bytes: usize) -> Option<String> {
    let apollo = next_val
        .get("props")?
        .get("pageProps")?
        .get("__APOLLO_STATE__")?
        .as_object()?;
    let target_id = url
        .split('?')
        .next()
        .unwrap_or(url)
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric()));
    let mut out = String::new();
    let emit = |obj: &serde_json::Map<String, Value>, out: &mut String| {
        if let Some(t) = obj.get("title").and_then(|x| x.as_str()) {
            push_line(out, t, max_bytes);
        }
        if let Some(org) = obj.get("organizationName").and_then(|x| x.as_str()) {
            push_line(out, &format!("주최: {org}"), max_bytes);
        }
        for field in ["detail", "content", "description", "benefit", "target"] {
            if let Some(raw) = obj.get(field).and_then(|x| x.as_str()) {
                let clean = if raw.contains('<') {
                    fast_excerpt(raw, max_bytes / 2)
                } else {
                    raw.to_string()
                };
                for l in clean.lines() {
                    push_line(out, l, max_bytes);
                }
            }
        }
    };
    if let Some(id) = target_id
        && let Some(obj) = apollo
            .get(&format!("Activity:{id}"))
            .and_then(|v| v.as_object())
    {
        emit(obj, &mut out);
    } else if let Some(obj) = apollo
        .iter()
        .find_map(|(k, v)| k.starts_with("Activity:").then(|| v.as_object()).flatten())
    {
        emit(obj, &mut out);
    }
    (!out.is_empty()).then_some(out)
}

/// URL과 응답 원문 형식(HTML, EvalAI JSON, Next.js __NEXT_DATA__, Aifactory RSC)에 맞게 본문을 뽑는다.
pub fn fast_excerpt_for_url(url: &str, raw: &str, max_bytes: usize) -> String {
    if raw.trim_start().starts_with('{')
        && url.contains("eval.ai")
        && let Some((_, txt)) = parse_evalai_json(raw, max_bytes)
        && !txt.is_empty()
    {
        return txt;
    }
    let dom = Html::parse_document(raw);
    let mut body = fast_excerpt_dom(&dom, max_bytes);
    if url.contains("devfolio.co")
        && let Some(sc) = dom.select(next_data_sel()).next()
        && let Ok(nv) = serde_json::from_str::<Value>(&sc.text().collect::<String>())
        && let Some((_, txt)) = extract_devfolio_next(&nv, max_bytes)
        && txt.chars().count() > body.chars().count()
    {
        body = txt;
    } else if url.contains("linkareer.com")
        && body.trim().chars().count() < 120
        && let Some(sc) = dom.select(next_data_sel()).next()
        && let Ok(nv) = serde_json::from_str::<Value>(&sc.text().collect::<String>())
        && let Some(txt) = extract_linkareer_next(url, &nv, max_bytes)
        && txt.chars().count() > body.chars().count()
    {
        body = txt;
    } else if url.contains("aifactory.space") && body.trim().chars().count() < 120 {
        let rsc = extract_aifactory_rsc(&dom, raw, max_bytes);
        if rsc.chars().count() > body.chars().count() {
            body = rsc;
        }
    }
    if body.trim().chars().count() < 20 {
        for m in dom.select(meta_sel()) {
            if let Some(c) = m.value().attr("content") {
                push_line(&mut body, c, max_bytes);
            }
        }
    }
    body
}

fn parse_iso_kst(s: &str) -> Option<(String, String)> {
    let clean = s.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(clean) {
        let local = dt.with_timezone(&kst());
        return Some((
            local.format("%Y-%m-%d").to_string(),
            local.format("%H:%M").to_string(),
        ));
    }
    if let Some(prefix) = clean.get(..10)
        && (clean.len() == 10
            || matches!(
                clean.as_bytes().get(10),
                Some(b'T' | b't' | b' ' | b'Z' | b'+' | b'-')
            ))
        && let Ok(d) = NaiveDate::parse_from_str(prefix, "%Y-%m-%d")
    {
        return Some((d.format("%Y-%m-%d").to_string(), String::new()));
    }
    None
}

fn parse_kor_date(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    for i in 0..bytes.len() {
        if i + 6 <= bytes.len() && bytes[i..i + 4].iter().all(|b| b.is_ascii_digit()) {
            let mut nums = [0u32; 3];
            let mut idx = 0;
            let mut pos = i;
            while pos < bytes.len() && idx < 3 {
                if bytes[pos].is_ascii_digit() {
                    let start = pos;
                    while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                        pos += 1;
                    }
                    if let Ok(v) = s[start..pos].parse::<u32>() {
                        nums[idx] = v;
                        idx += 1;
                    }
                    while pos < bytes.len()
                        && matches!(bytes[pos], b'.' | b'/' | b'-' | b' ' | b'\t')
                    {
                        pos += 1;
                    }
                } else {
                    break;
                }
            }
            if idx == 3
                && (1900..=2199).contains(&nums[0])
                && let Some(nd) = NaiveDate::from_ymd_opt(nums[0] as i32, nums[1], nums[2])
            {
                return Some(nd.format("%Y-%m-%d").to_string());
            }
        }
    }
    None
}

fn date_after_keys(seg: &str, keys: &[&str]) -> Option<String> {
    let min_pos = keys.iter().filter_map(|k| seg.find(k)).min()?;
    parse_kor_date(&seg[min_pos..])
}

fn date_after_keys_ci(seg: &str, lower: &str, keys_lower: &[&str]) -> Option<String> {
    let min_pos = keys_lower.iter().filter_map(|k| lower.find(k)).min()?;
    let tail = seg.get(min_pos..).unwrap_or(seg);
    parse_kor_date(tail).or_else(|| parse_kor_date(seg))
}

fn parse_clock(s: &str) -> Option<String> {
    for tok in s.split_whitespace() {
        let t = tok.trim_end_matches(|c: char| !c.is_ascii_digit() && c != ':');
        if t.len() == 5 && t.as_bytes()[2] == b':' && NaiveTime::parse_from_str(t, "%H:%M").is_ok()
        {
            return Some(t.to_string());
        }
    }
    None
}

struct ScannedFields {
    start: Option<String>,
    deadline: Option<String>,
    clock: Option<String>,
    announcement: Option<String>,
    eligibility: Option<String>,
    attendance: Option<String>,
    reward: Option<String>,
    evidence: Vec<String>,
}

fn is_heading_only(seg: &str, labels: &[&str]) -> bool {
    let mut rest = seg.to_lowercase();
    for l in labels {
        rest = rest.replace(&l.to_lowercase(), "");
    }
    let clean: String = rest
        .chars()
        .filter(|c| c.is_alphanumeric() || ('\u{ac00}'..='\u{d7a3}').contains(c))
        .filter(|c| !c.is_ascii_digit())
        .collect();
    clean.is_empty()
}

fn is_other_heading(s: &str, own_labels: &[&str]) -> bool {
    let lower = s.to_lowercase();
    if own_labels
        .iter()
        .any(|l| lower.starts_with(&l.to_lowercase()))
    {
        return false;
    }
    [
        "접수기간",
        "접수 기간",
        "접수마감",
        "접수 마감",
        "신청기간",
        "공모일정",
        "결과 발표",
        "발표일",
        "시상규모",
        "시상 규모",
        "총상금",
        "총 상금",
        "시상내역",
        "주최",
        "주관",
        "후원",
        "분야",
        "홈페이지",
        "문의",
        "참가대상",
        "지원대상",
        "지원 대상",
        "참가자격",
        "참가 자격",
        "응모대상",
        "submission period",
        "deadline",
        "eligibility",
        "prizes",
        "rules",
    ]
    .iter()
    .any(|k| !own_labels.contains(k) && (lower.starts_with(k) || lower == *k))
}

fn with_lookahead(segs: &[&str], idx: usize, labels: &[&str], limit: usize) -> String {
    let cur = segs[idx];
    if !is_heading_only(cur, labels) {
        return cur.chars().take(limit).collect();
    }
    let mut joined = cur.trim_end_matches(':').trim().to_string();
    let mut appended = 0;
    for next in segs.iter().skip(idx + 1).take(4) {
        let trimmed = next.trim();
        if trimmed.is_empty() || is_other_heading(trimmed, labels) {
            break;
        }
        if is_heading_only(trimmed, labels) {
            continue;
        }
        joined.push_str(if appended == 0 { " · " } else { ", " });
        joined.push_str(trimmed);
        appended += 1;
        if joined.chars().count() >= limit {
            break;
        }
    }
    joined.chars().take(limit).collect()
}

fn scan_lines(text: &str) -> ScannedFields {
    let mut start = None;
    let mut deadline = None;
    let mut clock = None;
    let mut announcement = None;
    let mut eligibility = None;
    let mut attendance = None;
    let mut reward = None;
    let mut evidence = Vec::new();

    let segs: Vec<&str> = text
        .split(['\n', '|', ';'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    for (idx, &seg) in segs.iter().enumerate() {
        if evidence.len() >= 6 {
            break;
        }
        let lower = seg.to_lowercase();
        let snippet: String = seg.chars().take(120).collect();
        let mut matched = false;
        if (seg.contains("접수기간")
            || seg.contains("접수 기간")
            || seg.contains("신청기간")
            || seg.contains("참가 신청 및 접수")
            || seg.contains("공모일정")
            || lower.contains("submission period"))
            && let Some(d1) = date_after_keys_ci(
                seg,
                &lower,
                &[
                    "접수기간",
                    "접수 기간",
                    "신청기간",
                    "참가 신청 및 접수",
                    "공모일정",
                    "submission period",
                ],
            )
        {
            if start.is_none() {
                start = Some(d1);
            }
            if let Some((_, rest)) = seg.split_once('~').or_else(|| seg.split_once(" - ")) {
                if let Some(d2) = parse_kor_date(rest)
                    && deadline.is_none()
                {
                    deadline = Some(d2);
                }
                if clock.is_none() {
                    clock = parse_clock(rest).or_else(|| parse_clock(seg));
                }
            } else if clock.is_none() {
                clock = parse_clock(seg);
            }
            matched = true;
        }
        if (seg.contains("접수 마감")
            || seg.contains("접수마감")
            || seg.contains("신청 마감")
            || seg.contains("작품 제출")
            || lower.contains("deadline"))
            && let Some(d) = date_after_keys_ci(
                seg,
                &lower,
                &[
                    "접수 마감",
                    "접수마감",
                    "신청 마감",
                    "작품 제출",
                    "deadline",
                ],
            )
        {
            if deadline.is_none() {
                deadline = Some(d);
            }
            if clock.is_none() {
                let tail = seg.split_once('~').map(|(_, r)| r).unwrap_or(seg);
                clock = parse_clock(tail).or_else(|| parse_clock(seg));
            }
            matched = true;
        }
        let is_pitch_or_eval = seg.contains("발표 심사")
            || seg.contains("발표심사")
            || seg.contains("발표 평가")
            || seg.contains("발표평가")
            || seg.contains("발표회")
            || seg.contains("자료 제출")
            || lower.contains("pt 발표");
        let is_real_ann = seg.contains("결과 발표")
            || seg.contains("결과발표")
            || seg.contains("선정 결과 발표")
            || seg.contains("심사 결과")
            || seg.contains("수상작 발표")
            || seg.contains("수상자 발표")
            || seg.contains("합격자 발표")
            || seg.contains("발표일")
            || lower.contains("winners announced");
        if is_real_ann
            && !is_pitch_or_eval
            && let Some(d) = date_after_keys(
                seg,
                &[
                    "선정 결과 발표",
                    "결과 발표",
                    "결과발표",
                    "심사 결과",
                    "수상작 발표",
                    "수상자 발표",
                    "합격자 발표",
                    "발표일",
                ],
            )
            .or_else(|| {
                if lower.contains("winners announced") {
                    date_after_keys_ci(seg, &lower, &["winners announced"])
                } else {
                    None
                }
            })
        {
            if announcement.is_none() {
                announcement = Some(d);
            }
            matched = true;
        }
        if eligibility.is_none()
            && (seg.contains("지원대상")
                || seg.contains("지원 대상")
                || seg.contains("지원자격")
                || seg.contains("지원 자격")
                || seg.contains("참가대상")
                || seg.contains("참가 대상")
                || seg.contains("참가자격")
                || seg.contains("참가 자격")
                || seg.contains("응모대상")
                || seg.contains("모집대상")
                || lower.contains("eligibility")
                || lower.contains("who can participate"))
        {
            const ELIG_LABELS: &[&str] = &[
                "지원대상",
                "지원 대상",
                "지원자격",
                "지원 자격",
                "참가대상",
                "참가 대상",
                "참가자격",
                "참가 자격",
                "응모대상",
                "모집대상",
                "eligibility",
                "who can participate",
                "3.",
                "1.",
                "2.",
            ];
            let full = with_lookahead(&segs, idx, ELIG_LABELS, 160);
            if !is_heading_only(&full, ELIG_LABELS) {
                eligibility = Some(full);
                matched = true;
            }
        }
        if attendance.is_none()
            && (seg.contains("대회지역")
                || seg.contains("오프라인")
                || seg.contains("현장 참가")
                || seg.contains("온라인")
                || lower.contains("in-person"))
        {
            let has_on = seg.contains("온라인") || lower.contains("online");
            let has_off = seg.contains("오프라인")
                || seg.contains("현장")
                || lower.contains("in-person")
                || seg.contains("대회지역");
            if has_on && has_off {
                attendance = Some("hybrid".into());
            } else if has_off {
                attendance = Some("onsite".into());
            } else if has_on {
                attendance = Some("remote".into());
            }
        }
        if reward.is_none()
            && (seg.contains("시상규모")
                || seg.contains("시상 규모")
                || seg.contains("총상금")
                || seg.contains("총 상금")
                || seg.contains("시상내역")
                || lower.contains("total prize")
                || lower.contains("prize pool"))
        {
            const REWARD_LABELS: &[&str] = &[
                "시상규모",
                "시상 규모",
                "총상금",
                "총 상금",
                "시상내역",
                "total prize",
                "prize pool",
            ];
            let full = with_lookahead(&segs, idx, REWARD_LABELS, 120);
            if !is_heading_only(&full, REWARD_LABELS) {
                reward = Some(full);
                matched = true;
            }
        }
        if matched && !evidence.contains(&snippet) {
            evidence.push(snippet);
        }
    }
    ScannedFields {
        start,
        deadline,
        clock,
        announcement,
        eligibility,
        attendance,
        reward,
        evidence,
    }
}

/// 공고 HTML 원문에서 JSON-LD, 메타태그, 구조화된 날짜·자격을 <3ms 내 결정론적으로 뽑는다.
pub fn extract_deterministic(url: &str, _title: &str, raw: &str) -> Value {
    let t0 = Instant::now();
    let dom = Html::parse_document(raw);
    let mut start_date = String::new();
    let mut deadline = String::new();
    let mut time = String::new();
    let mut announcement = String::new();
    let mut eligibility = String::new();
    let mut reward = String::new();
    let mut evidence: Vec<String> = Vec::new();

    let mut ld_conflict = false;
    let mut ld_is_event = false;
    for script in dom.select(ld_sel()) {
        let body = script.text().collect::<String>();
        if let Ok(v) = serde_json::from_str::<Value>(&body) {
            let kind_ok = match v.get("@type").and_then(|x| x.as_str()) {
                Some(t) => matches!(
                    t.to_ascii_lowercase().as_str(),
                    "event"
                        | "hackathon"
                        | "competition"
                        | "contest"
                        | "educationevent"
                        | "socialevent"
                ),
                None => false,
            };
            if v.get("@type").is_some() && !kind_ok {
                continue;
            }
            if kind_ok {
                ld_is_event = true;
            }
            if let Some(s) = v.get("startDate").and_then(|x| x.as_str())
                && let Some((d, _)) = parse_iso_kst(s)
            {
                start_date = d;
                evidence.push(format!("JSON-LD startDate: {s}"));
            }
            if let Some(s) = v.get("endDate").and_then(|x| x.as_str())
                && let Some((d, tm)) = parse_iso_kst(s)
            {
                deadline = d;
                if !tm.is_empty() {
                    time = tm;
                }
                evidence.push(format!("JSON-LD endDate: {s}"));
            }
        }
    }

    let mut fallback_elig = String::new();
    let mut fallback_reward = String::new();
    if raw.trim_start().starts_with('{')
        && url.contains("eval.ai")
        && let Some((ev, _)) = parse_evalai_json(raw, 12000)
    {
        if let Some(s) = ev.get("start_date").and_then(|x| x.as_str())
            && let Some((d, _)) = parse_iso_kst(s)
        {
            start_date = d;
            evidence.push(format!("EvalAI start_date: {s}"));
        }
        if let Some(e) = ev.get("end_date").and_then(|x| x.as_str())
            && let Some((d, tm)) = parse_iso_kst(e)
        {
            deadline = d;
            if !tm.is_empty() {
                time = tm;
            }
            evidence.push(format!("EvalAI end_date: {e}"));
        }
        if let Some(team) = ev.get("max_team_members").and_then(|x| x.as_u64()) {
            fallback_elig = format!("팀 최대 {team}명");
        }
        if ev.get("has_prize").and_then(|x| x.as_bool()) == Some(true) {
            fallback_reward = "상금/시상 있음".into();
        }
    }

    if url.contains("devfolio.co")
        && let Some(sc) = dom.select(next_data_sel()).next()
        && let Ok(nv) = serde_json::from_str::<Value>(&sc.text().collect::<String>())
        && let Some((nv, _)) = extract_devfolio_next(&nv, 12000)
        && let Some(hack) = nv.pointer("/props/pageProps/hackathon")
    {
        if let Some(s) = hack
            .pointer("/settings/reg_starts_at")
            .or_else(|| hack.get("starts_at"))
            .and_then(|x| x.as_str())
            && let Some((d, _)) = parse_iso_kst(s)
        {
            start_date = d;
            evidence.push(format!("Devfolio start: {s}"));
        }
        if let Some(e) = hack
            .get("ends_at")
            .or_else(|| hack.pointer("/settings/reg_ends_at"))
            .and_then(|x| x.as_str())
            && let Some((d, tm)) = parse_iso_kst(e)
        {
            deadline = d;
            if !tm.is_empty() {
                time = tm;
            }
            evidence.push(format!("Devfolio ends_at: {e}"));
        }
        if let Some(val) = nv
            .pointer("/props/pageProps/aggregatePrizeValue")
            .and_then(|x| x.as_f64())
            && val > 0.0
        {
            let cur = nv
                .pointer("/props/pageProps/aggregatePrizeCurrency")
                .and_then(|x| x.as_str())
                .unwrap_or("USD");
            reward = format!("{cur} {}", val as u64);
        }
    }

    if url.contains("aifactory.space") {
        let norm = raw.replace("\\\"", "\"");
        for key in ["participationDeadline", "endDate", "startDate"] {
            let needle = format!("\"{key}\":\"");
            if let Some(pos) = norm.find(&needle)
                && let Some(val) = norm[pos + needle.len()..].split('"').next()
                && let Some((d, tm)) = parse_iso_kst(val)
            {
                if key == "startDate" && start_date.is_empty() {
                    start_date = d;
                } else if (key == "participationDeadline" || deadline.is_empty())
                    && key != "startDate"
                {
                    deadline = d;
                    if !tm.is_empty() {
                        time = tm;
                    }
                    evidence.push(format!("AI팩토리 {key}: {val}"));
                }
            }
        }
    }

    let plain = fast_excerpt_for_url(url, raw, 12000);
    let scanned = scan_lines(&plain);
    if start_date.is_empty()
        && let Some(s) = scanned.start
    {
        start_date = s;
    }
    if let Some(ref body_d) = scanned.deadline {
        if deadline.is_empty() {
            deadline = body_d.clone();
        } else if deadline != *body_d {
            ld_conflict = true;
            evidence.push(format!("JSON-LD({deadline})·본문 마감({body_d}) 불일치"));
            if !url.contains("devpost.com") {
                deadline = body_d.clone();
            }
        }
    }
    if time.is_empty()
        && let Some(t) = scanned.clock
    {
        time = t;
    }
    if announcement.is_empty()
        && let Some(a) = scanned.announcement
    {
        announcement = a;
    }
    if eligibility.is_empty() {
        if let Some(el) = scanned.eligibility {
            eligibility = el;
        } else if !fallback_elig.is_empty() {
            eligibility = fallback_elig;
        }
    }
    if reward.is_empty() {
        if let Some(rw) = scanned.reward {
            reward = rw;
        } else if !fallback_reward.is_empty() {
            reward = fallback_reward;
        }
    }
    let attendance = scanned.attendance.unwrap_or_default();
    for e in scanned.evidence {
        if !evidence.contains(&e) && evidence.len() < 6 {
            evidence.push(e);
        }
    }

    if let Some(m) = dom.select(meta_sel()).next()
        && let Some(desc) = m.value().attr("content")
        && reward.is_empty()
        && (desc.contains("상금")
            || desc.contains("만원")
            || desc.contains('$')
            || desc.contains("지원"))
    {
        reward = desc.chars().take(120).collect();
    }

    let strong_ld = !ld_conflict && (ld_is_event || evidence.len() >= 2 || !start_date.is_empty());
    let confidence = if !deadline.is_empty() && !evidence.is_empty() && !ld_conflict && strong_ld {
        "high"
    } else if !evidence.is_empty() {
        "medium"
    } else {
        "low"
    };

    let mut missing = Vec::new();
    if deadline.is_empty() {
        missing.push("마감일");
    }
    if time.is_empty() {
        missing.push("마감 시각");
    }
    if announcement.is_empty() {
        missing.push("발표일");
    }
    if eligibility.is_empty() {
        missing.push("지원 자격");
    }

    let elapsed_us = t0.elapsed().as_micros() as u64;
    let _now_utc = Utc::now().timestamp();
    json!({
        "startDate": start_date,
        "deadline": deadline,
        "time": time,
        "announcement": announcement,
        "eligibility": eligibility,
        "attendance": attendance,
        "reward": reward,
        "confidence": confidence,
        "evidence": evidence,
        "missingFields": missing,
        "elapsedMs": (elapsed_us as f64) / 1000.0
    })
}
