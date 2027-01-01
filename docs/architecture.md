# 모아 구조

[README](../README.md)에 있던 파일 안내를 이리로 옮겼음. 소스 파일은 저장소 맨 위에 다 모여 있고, 화면용 HTML·CSS·JS는 빌드할 때 실행 파일 안으로 들어감(`시작.rs`의 `include_str!`).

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

## 보안 설계

- 로컬 서버는 `127.0.0.1:43781`에만 붙어 있고, 요청마다 `Host`·`Origin` 헤더를 확인함. 페이지가 불러올 수 있는 자원은 CSP(Content-Security-Policy)로 막아 뒀음.
- 공고를 받아 올 때는 공개 IP가 맞는지 먼저 보고 그 주소로만 연결함(`is_public_ip`). 그래서 SSRF(서버를 속여 내부망 주소를 대신 부르게 하는 공격)나 DNS 리바인딩이 안 먹힘.
- 리다이렉트는 같은 호스트의 HTTPS일 때만, 두 번까지 따라감(`feed_cache.rs`의 `hop < 2`).
