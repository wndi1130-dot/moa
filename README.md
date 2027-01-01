<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/brand/hero-dark.svg">
  <img src=".github/brand/hero-light.svg" alt="모아. 공모전·해커톤 일정을 접수부터 발표까지 한눈에. 공모전마다 접수에서 마감까지 가로 막대가 놓이고 발표일까지 선이 이어짐. 오늘을 가리키는 호박색 세로선이 모든 줄을 가로지름." width="100%">
</picture>

# 모아 (Moa)

[![CI](https://github.com/wndi1130-dot/moa/actions/workflows/ci.yml/badge.svg)](https://github.com/wndi1130-dot/moa/actions/workflows/ci.yml)

공모전이랑 해커톤을 몇 개씩 같이 준비하면 접수·마감·발표 날짜가 사이트마다 흩어져 있어서 그것만 챙기는 데도 시간이 꽤 듦. 그래서 공개 피드 18개에서 공고를 긁어 오고, 대회마다 접수부터 발표까지 한 줄 막대로 이어 보여 주는 Windows 데스크톱 앱을 만들었음. 가입도 클라우드 서버도 없이 실행 파일 하나로 돌고, 일정과 지원 기록은 내 PC에만 남음.

[내려받기](https://github.com/wndi1130-dot/moa/releases/latest) · [시작하기](모아_시작하기.md) · [사용법](사용법.md) · [에이전트 연동](연동안내.md) · [기능 자세히](docs/features.md) · [English](README.en.md)

![모아 기간 보기. 대회마다 접수~마감 막대와 발표까지 이어지는 선, 오늘을 가리키는 세로선이 보임.](docs/screenshots/timeline-my-schedule.png)

## 할 수 있는 것

- 공고는 피드 18개(국내 13개, 해외 5개)에서 모아 옴. 사이트로는 국내가 해커블, 콘테스트코리아, Dev-Event, AI팩토리, 데이커, 위비티, 링커리어, 캠퍼스픽, 씽굿, 올콘이고 해외가 Devpost, Devfolio, EvalAI, Hack Club임. 홍보나 팔로우 이벤트 같은 공고는 걸러 냄.
- 일정은 주간 시간표, 기간 보기, 세로 달력, 월간 달력 넷 중 편한 걸로 보면 되고, 같은 대회의 단계끼리는 선으로 이어 줌.
- 신분·지역·개인/팀 조건을 정해 두면 안 맞는 공고에 경고를 띄우거나 아예 숨김.
- 마감이 3일 안으로 남으면 위쪽 배지와 Windows 알림으로 알려 줌.
- 크기는 v2.5.0 릴리스 기준 `모아.exe`가 약 3.7 MB, `moa-sync.exe`가 약 0.84 MB임.
- 데이터는 `%LOCALAPPDATA%\Moa` 아래에만 저장함. 백업(JSON)과 달력 파일(ICS)로 내보낼 수 있음.

![모아 공고 탐색 화면](docs/screenshots/discovery-feeds.png)

## 시작하기

### 받아서 바로 실행

[Releases (v2.5.0)](https://github.com/wndi1130-dot/moa/releases/latest)에서 받으면 설치 없이 바로 켜짐.

- 실행 파일만: [`Moa-v2.5.0-windows-x64.exe`](https://github.com/wndi1130-dot/moa/releases/latest/download/Moa-v2.5.0-windows-x64.exe)
- 전체 묶음(`모아.exe`, `moa-sync.exe`, 사용 안내): [`moa-v2.5.0-windows-x64.zip`](https://github.com/wndi1130-dot/moa/releases/latest/download/moa-v2.5.0-windows-x64.zip)
- 받은 파일 확인용 해시: [`SHA256SUMS.txt`](https://github.com/wndi1130-dot/moa/releases/latest/download/SHA256SUMS.txt)

> 처음 켤 때 Windows SmartScreen(`Windows의 PC 보호`) 창이 뜰 수 있음. 서명 안 한 오픈소스 실행 파일이라 뜨는 안내임. **추가 정보 → 실행**을 누르면 되고, 그게 꺼려지면 아래처럼 소스에서 직접 빌드해도 됨.

### 소스에서 빌드

Windows 10이나 11(Microsoft Edge WebView2 런타임 포함)과 Rust stable MSVC 툴체인(`edition = 2024`)이 있어야 함.

```powershell
git clone https://github.com/wndi1130-dot/moa.git
cd moa
cargo test --locked
cargo build --release --locked --bins
.\target\release\contest-day.exe
```

### 에이전트랑 같이 쓰기

`moa-sync`는 AI 코딩 에이전트나 터미널에서 지원 기록을 읽고 쓰는 명령줄 도구임.

```powershell
.\target\release\moa-sync.exe guide      # 연동 안내 보기
.\target\release\moa-sync.exe contract   # 연동 계약(JSON) 보기
.\target\release\moa-sync.exe list       # 저장된 지원 기록 보기
.\target\release\moa-sync.exe status     # 기록 수와 7일 안 마감 요약
```

기록을 남기는 `record` 명령과 입력 형식은 [연동안내.md](연동안내.md)에 적어 뒀음. `--dry-run`을 붙이면 저장은 안 하고 검사만 함.

## 돌아가는 방식

```mermaid
flowchart LR
  F[공개 피드 18곳] --> C[공고.rs 수집과 거르기]
  C --> K[디스크 캐시]
  K --> S[로컬 서버 127.0.0.1:43781]
  S --> W[WebView2 창]
  S --> J[records.json 지원 기록]
  A[에이전트 · moa-sync] --> J
```

앱을 켜면 내 PC 안에서만 열리는 로컬 서버가 뜨고, WebView2 창이 그 화면을 띄워 줌. 파일마다 맡은 일과 보안 설계는 [docs/architecture.md](docs/architecture.md)에 정리해 뒀음.

## 안 하는 것과 한계

- 주최 측에 신청서를 내거나 외부 서비스에 알아서 접수하지 않음. `신청하기`를 눌러도 작업 요청문을 복사하고 `준비 중`으로 로컬에 기록하는 데서 끝남.
- 공고 날짜는 각 사이트의 공개 글에서 뽑아 오는 거라 틀리거나 빠질 수 있음. 저장하기 전에 원문이랑 한 번 맞춰 보는 게 좋음.
- 워커 비교를 켜면 고른 공개 공고 한 건이 로컬 AI CLI(Claude Code, DeepSeek, Antigravity)로 넘어가고, 그 서비스 이용량이 깎일 수 있음. 개인 달력이나 지원 기록은 안 보냄.
- 배포와 CI 시험은 Windows에서만 하고 있음. 실행 파일에는 서명을 안 했음.

## 더 보기

- [모아_시작하기.md](모아_시작하기.md): 화면마다 처음 써 보는 법
- [사용법.md](사용법.md): 화면과 단축키 정리
- [연동안내.md](연동안내.md): `moa-sync` 연동 규칙(`moa-sync guide`가 찍어 주는 글과 같음)
- [docs/features.md](docs/features.md): 화면 미리보기 네 장, 만든 이유, 기능 표
- [docs/architecture.md](docs/architecture.md): 파일 구조와 보안 설계

## 라이선스

[MIT License](LICENSE) © 2026 wndi1130-dot

<sub>[귀제비](https://wndi1130-dot.github.io/)가 만들었음</sub>
