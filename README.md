# 모아 (Moa) — 국내외 공모전·해커톤 일정 & 공고 탐색 데스크톱 앱

**모아(Moa)**는 국내외 공모전·해커톤 **18개 공개 피드**를 자동 수집하고, 접수 시작부터 중간 점검·마감·결과 발표까지의 다단계 흐름을 클릭 없이 한눈에 관리하는 **로컬 퍼스트 Rust + WebView2 데스크톱 앱**입니다.

계정 가입·클라우드 서버·외부 API 키 없이 단일 실행 파일(`~3.7 MB`)로 바로 실행되며, 모든 일정과 지원 기록은 내 PC(`%LOCALAPPDATA%\Moa`)에만 보관됩니다.

> **Moa** is a local-first Windows desktop app (Rust + WebView2, ~3.7 MB release binary) that aggregates **18 domestic & global contest/hackathon feeds**, visualizes multi-stage timelines (registration -> submission -> results) without clicks, checks personal eligibility constraints, and syncs schedules with AI coding agents via a local CLI (`moa-sync`).

---

## 화면 미리보기

### 1. 기간 보기 — 내 일정 & 다단계 SVG 연결선
접수 시작~마감 기간 막대, 시작일 미확인 마름모(`◆`), 조건부 후속 일정(점선), 10칸 긴박도 미터, 해커톤·해외·원격/현장 배지를 한 화면에서 보여 줍니다.

![모아 기간 보기 - 내 일정](docs/screenshots/timeline-my-schedule.png)

### 2. 공고 탐색 — 국내외 18개 피드 & 노이즈 자동 필터
해커블·콘테스트코리아·Dev-Event·AI팩토리·데이커·위비티·링커리어·캠퍼스픽·씽굿·올콘·Devpost·Devfolio·EvalAI·Hack Club에서 수집한 공고를 유형·참가 방식·내 참가 조건으로 필터링합니다.

![모아 공고 탐색](docs/screenshots/discovery-feeds.png)

### 3. 기간 보기 — 모집 공고 탐색 (실제 수집 화면)
수집한 공개 공고의 마감일·진행률·발표 예정일을 타임라인으로 바로 대조하고, 원하는 대회를 1클릭으로 내 일정 체인에 담을 수 있습니다.

![모아 기간 보기 - 모집 공고](docs/screenshots/timeline-public-contests.png)

### 4. 주간 시간표 — 대회 흐름 & 00–24h 시간표
이번 주에 걸쳐 진행되는 다일 대회 흐름 바, 시간별 마감 블록, 오른쪽 미니 달력과 임박 마감 알림을 함께 제공합니다.

![모아 주간 시간표](docs/screenshots/weekly-schedule.png)

---

## 왜 만들었나요?

공모전과 해커톤을 여러 개 병행하다 보면 공고 사이트마다 흩어진 일정을 확인하는 것만으로도 시간이 많이 듭니다. 접수 시작일·서류 마감·본선 제출·결과 발표가 각각 따로 놀고, 해외 해커톤은 시차 변환까지 직접 챙겨야 하며, 막상 눌러 보면 SNS 팔로우 이벤트나 참가 자격이 맞지 않는 공고인 경우도 많습니다.

**모아**는 이 반복 작업을 하나의 가벼운 로컬 창으로 묶기 위해 만들었습니다.

- **수집과 정제 자동화**: 국내 13곳·해외 5곳(총 18개 공개 피드)을 병렬 수집하고, 기업 홍보·SNS 팔로우 이벤트 같은 노이즈를 자동 제외합니다.
- **클릭 없는 단계 시각화**: 같은 대회의 접수·준비·마감·발표 일정을 SVG 연결선으로 묶어 주간 시간표·기간 보기·세로 달력·월간 달력 모두에서 흐름을 바로 파악할 수 있습니다.
- **내 참가 조건 자동 대조**: 신분(대학생/일반인), 지역(원격·전국만), 개인/팀 조건을 설정하면 맞지 않는 공고에 경고 배지를 띄우거나 숨깁니다.
- **원문 자동 추출 & AI 워커 비교**: 공고 상세에서 JSON-LD·SPA(EvalAI API, Devfolio/Linkareer/AI팩토리 등) 원문을 추출해 접수·마감·발표·시상·자격을 정리하고, 필요하면 선택한 공개 공고 한 건만 로컬 AI CLI 워커(Claude Code · DeepSeek · Antigravity)에 보내 핵심 요건을 비교할 수 있습니다.
- **D-3 임박 알림 & 로컬 안전성**: 3일 이내 미완료 마감을 상단 배지·사이드 카드·Windows 토스트로 알려주며, 외부 자동 접수나 개인 기록 전송은 절대 수행하지 않습니다.

---

## 주요 기능 및 실측 수치

| 항목 | 세부 내용 |
| --- | --- |
| **수집 피드 (18곳)** | **국내 13**: 해커블(해커톤·공모전), 콘테스트코리아(IT/학술·창업), Dev-Event, AI팩토리, 데이커, 위비티(SW/게임·공학/논문), 링커리어, 캠퍼스픽, 씽굿, 올콘<br>**해외 5**: Devpost(2페이지), Devfolio, EvalAI, Hack Club |
| **릴리즈 바이너리 크기** | `contest-day.exe`(모아) ~3.7 MB · `moa-sync.exe` ~0.84 MB (thin LTO + symbol strip) |
| **로컬 캐시 & 응답 속도** | 디스크 SWR 캐시 히트 `14.4 ms`, 병렬 TLS 피드 수집 `~1.98 s` (순차 `8.2 s` 대비 4.1×), 결정론 원문 추출(`/inspect`) 캐시 `40 ms` |
| **보안·안전 설계** | `127.0.0.1:43781` 로컬 전용 바인딩, 엄격한 `Host`/`Origin`/CSP 헤더 검증, 커스텀 DNS 리졸버 `is_public_ip` 핀 고정(SSRF·DNS 리바인딩 차단), Same-Host HTTPS 리다이렉트 2홉 제한 |
| **테마 & 편의 기능** | 스톤 라이트 / 다크 유리 테마 전환, `Ctrl+K` 통합 검색, JSON 백업·복원, `.ics` 달력 내보내기, 1클릭 다단계 일정 분할 |
| **AI 코딩 에이전트 연동** | `moa-sync` CLI(`contract`, `status`, `search`, `record --dry-run`, `list`, `guide`) 및 자연어 참가 요청(`"이 공모전 하자"`) 로컬 훅 연동 |

---

## 빠른 시작 (Quick Start)

### 1. Windows 바로 실행 (설치 불필요)

[**Releases (v2.5.0)**](https://github.com/wndi1130-dot/moa/releases/latest)에서 받아 바로 실행할 수 있습니다.

- **단일 실행 파일 (GUI만 바로 실행)**: [`Moa-v2.5.0-windows-x64.exe`](https://github.com/wndi1130-dot/moa/releases/latest/download/Moa-v2.5.0-windows-x64.exe) (~3.7 MB)
- **전체 묶음 (`모아.exe` + `moa-sync.exe` + 사용 안내)**: [`moa-v2.5.0-windows-x64.zip`](https://github.com/wndi1130-dot/moa/releases/latest/download/moa-v2.5.0-windows-x64.zip)
- **무결성 검증**: [`SHA256SUMS.txt`](https://github.com/wndi1130-dot/moa/releases/latest/download/SHA256SUMS.txt)

> 처음 실행할 때 Windows SmartScreen(`Windows의 PC 보호`) 창이 뜨면, 오픈소스 미서명 바이너리 안내이므로 **추가 정보 → 실행**을 눌러 진행하거나 아래 방법으로 소스에서 직접 빌드해 실행할 수 있습니다.

### 2. 소스에서 직접 빌드

#### 요구 사항
- **Windows 10 / 11** (Microsoft Edge WebView2 런타임 내장)
- **Rust 툴체인** (`edition = 2024`, stable MSVC)

#### 빌드 및 실행

```powershell
git clone https://github.com/wndi1130-dot/moa.git
cd moa

# 테스트 실행
cargo test --locked

# 릴리즈 빌드 (모아 GUI + moa-sync CLI)
cargo build --release --locked --bins

# 실행
.\target\release\contest-day.exe
```

### 에이전트 / CLI 연동 (`moa-sync`)

```powershell
# 연동 계약 및 안내 확인
.\target\release\moa-sync.exe guide
.\target\release\moa-sync.exe contract

# 로컬 지원 기록 조회 및 안전 검증(dry-run)
.\target\release\moa-sync.exe list
.\target\release\moa-sync.exe status
```

자세한 화면 사용법과 에이전트 연동 규약은 [모아_시작하기.md](모아_시작하기.md), [사용법.md](사용법.md), [연동안내.md](연동안내.md)에서 확인할 수 있습니다.

---

## 프로젝트 구조

```text
├── 시작.rs               # 로컬 HTTP 서버(127.0.0.1:43781) 및 WebView2 진입점
├── window.rs             # Windows WebView2 창 수명·단일 인스턴스 관리
├── memory_mode.rs        # 창 최소화/복원 시 WebView2 메모리 절약 모드 전환
├── 공고.rs               # 18개 국내외 공개 피드 수집기 & 노이즈 필터
├── feed_cache.rs         # 디스크 SWR 캐시·ETag/304·동일 호스트 리다이렉트 가드
├── detail_extract.rs     # SPA/JSON-LD/한글 공고 다중 줄 원문 정형 추출기
├── contract.rs           # 단계·일정 구분·피드 계약 SSOT
├── journal.rs            # 로컬 지원 기록 원자 저장소 (%LOCALAPPDATA%\Moa)
├── 동기화.rs             # moa-sync CLI (list / record / search / status / guide)
├── auto_start.rs         # 에이전트 대화 훅 자동 일정 등록기 (로컬 준비 중 기록 전용)
├── workers.rs            # 공고 비교 세션·검증 핸들러
├── worker_process.rs     # 선택적 로컬 AI CLI 워커 호출기
├── 화면.html / *.css / *.js  # 시간표·기간 보기·달력·공고 탐색·워커 비교 프론트엔드 (바이너리 내장)
└── tests/                # Rust 단위·통합 회귀 테스트 (journal, sources, v24_invariants)
```

---

## 라이선스

[MIT License](LICENSE) © 2026 wndi1130-dot
