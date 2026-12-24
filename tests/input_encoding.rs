use contest_day::journal::{INPUT_BYTES_MAX, decode_input, lost_korean};
use serde_json::Value;
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const BROKEN: &str = "{\"title\":\"?? ??? 2027\",\"deadline\":\"2027-02-10\"}";

fn utf16(text: &str, big_endian: bool) -> Vec<u8> {
    let mut out = if big_endian {
        vec![0xfe, 0xff]
    } else {
        vec![0xff, 0xfe]
    };
    for unit in text.encode_utf16() {
        if big_endian {
            out.extend(unit.to_be_bytes());
        } else {
            out.extend(unit.to_le_bytes());
        }
    }
    out
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "모아 입력 시험 {} {}-{}",
        name,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn parsed(body: &str) -> Value {
    serde_json::from_str(body).unwrap()
}

// 종료 코드, 표준 출력, 표준 오류를 함께 돌려준다.
fn run(args: &[&str], input: Option<&[u8]>, local: &Path) -> (i32, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_moa-sync"));
    command.args(args);
    command.env("LOCALAPPDATA", local);
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    if input.is_some() {
        command.stdin(Stdio::piped());
    } else {
        command.stdin(Stdio::null());
    }
    let mut child = command.spawn().expect("moa-sync 실행");
    if let Some(bytes) = input {
        child.stdin.as_mut().unwrap().write_all(bytes).unwrap();
    }
    let out = child.wait_with_output().unwrap();
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

#[test]
fn question_mark_korean_fails_on_stdin_but_passes_from_file() {
    assert!(lost_korean(BROKEN, &parsed(BROKEN)));
    let local = temp_dir("질문표");
    let records = local.join("Moa").join("records").join("records.json");
    let (code, stdout, stderr) = run(&["record"], Some(BROKEN.as_bytes()), &local);
    assert_eq!(code, 1, "{stderr}");
    assert!(stderr.contains("--file"), "{stderr}");
    assert!(stdout.is_empty(), "{stdout}");
    assert!(!records.exists(), "{}", records.display());

    let file = local.join("일정.json");
    std::fs::write(&file, BROKEN).unwrap();
    let path = file.to_str().unwrap();
    let (code, stdout, stderr) = run(&["record", "--file", path], None, &local);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(parsed(&stdout)["title"], "?? ??? 2027");
    assert!(records.exists(), "{}", records.display());
}

#[test]
fn surviving_text_passes_stdin() {
    for body in [
        "{\"title\":\"예시 공모전 2027\",\"deadline\":\"2027-02-10\"}",
        "{\"title\":\"\\uc608\\uc2dc \\uacf5\\ubaa8\\uc804 2027\",\"deadline\":\"2027-02-10\"}",
        "{\"title\":\"What is this?\",\"deadline\":\"2027-02-10\"}",
        "{\"title\":\"Q?? A (Really??)\",\"deadline\":\"2027-02-10\"}",
        // 파이썬 json.dumps의 기본 꼴: 글 전체가 ASCII여도 한글은 살아 있다.
        "{\"title\":\"\\uc65c??\",\"deadline\":\"2027-02-10\"}",
        "{\"title\":\"\\uc811\\uc218 \\ubc29\\ubc95?? \\ud655\\uc778\",\"deadline\":\"2027-02-10\"}",
        "{\"title\":\"a\",\"deadline\":\"2027-02-10\",\"url\":\"https://a.com/?a=1&b=??\"}",
    ] {
        assert!(!lost_korean(body, &parsed(body)), "{body}");
        let local = temp_dir("통과");
        let (code, stdout, stderr) = run(&["record", "--dry-run"], Some(body.as_bytes()), &local);
        assert_eq!(code, 0, "{body} {stderr}");
        assert_eq!(parsed(&stdout)["valid"], true, "{body}");
    }
}

#[test]
fn bom_encodings_are_decoded_and_broken_encodings_rejected() {
    let text = "{\"title\":\"예시 공모전 2027\",\"deadline\":\"2027-02-10\"}";
    let mut utf8_bom = vec![0xef, 0xbb, 0xbf];
    utf8_bom.extend(text.as_bytes());
    let le = utf16(text, false);
    let be = utf16(text, true);
    assert_eq!(decode_input(&utf8_bom).unwrap(), text);
    let mut twice = vec![0xef, 0xbb, 0xbf];
    twice.extend(&utf8_bom);
    assert_eq!(decode_input(&twice).unwrap(), text);
    assert_eq!(decode_input(&le).unwrap(), text);
    assert_eq!(decode_input(&be).unwrap(), text);
    assert_eq!(decode_input(text.as_bytes()).unwrap(), text);
    let full = format!("{:<1$}", "{\"title\":\"a\"}", INPUT_BYTES_MAX);
    assert_eq!(decode_input(full.as_bytes()).unwrap(), full);
    assert_eq!(decode_input(&utf16(&full, false)).unwrap(), full);
    assert!(decode_input(&utf16(&format!("{full} "), false)).is_err());
    let mut odd_le = le.clone();
    odd_le.pop();
    let mut odd_be = be.clone();
    odd_be.pop();
    assert!(decode_input(&odd_le).is_err());
    assert!(decode_input(&odd_be).is_err());
    let cp949 = b"{\"title\":\"\xc7\xd1\xb1\xdb\"}".to_vec();
    assert!(decode_input(&cp949).is_err());

    let local = temp_dir("비오엠");
    for (name, bytes) in [("utf8bom", &utf8_bom), ("le", &le), ("be", &be)] {
        let file = local.join(name).with_extension("json");
        std::fs::write(&file, bytes).unwrap();
        let path = file.to_str().unwrap();
        let (code, stdout, stderr) = run(&["record", "--file", path, "--dry-run"], None, &local);
        assert_eq!(code, 0, "{name} {stderr}");
        assert_eq!(parsed(&stdout)["record"]["title"], "예시 공모전 2027");
    }
    for (name, bytes) in [("oddbom", &odd_le), ("cp949", &cp949)] {
        let file = local.join(name).with_extension("json");
        std::fs::write(&file, bytes).unwrap();
        let path = file.to_str().unwrap();
        let (code, stdout, stderr) = run(&["record", "--file", path, "--dry-run"], None, &local);
        assert_eq!(code, 1, "{name} {stderr}");
        assert!(stdout.is_empty(), "{name} {stdout}");
    }
}
