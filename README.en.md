<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/brand/hero-dark.svg">
  <img src=".github/brand/hero-light.svg" alt="Moa. Contest and hackathon schedules, from registration to results, at a glance. Each contest gets a horizontal bar from registration to deadline with a line running on to the results date, and an amber vertical line marking today cuts across every row." width="100%">
</picture>

# Moa

[![CI](https://github.com/wndi1130-dot/moa/actions/workflows/ci.yml/badge.svg)](https://github.com/wndi1130-dot/moa/actions/workflows/ci.yml)

When I'm working on several contests and hackathons at once, the registration, deadline and results dates are scattered across different sites, and just keeping track of them eats real time. So I built Moa, a Windows desktop app that pulls listings from 18 public feeds and draws each contest as one bar running from registration to results. There's no sign-up and no cloud server. It runs from a single executable, and your schedule and application records stay on your PC.

[Download](https://github.com/wndi1130-dot/moa/releases/latest) · [Getting started (Korean)](모아_시작하기.md) · [Usage (Korean)](사용법.md) · [Agent integration (Korean)](연동안내.md) · [Features in detail (Korean)](docs/features.md) · [한국어](README.md)

![Moa's period view. Each contest shows a registration-to-deadline bar, a line continuing to the results date, and a vertical line for today.](docs/screenshots/timeline-my-schedule.png)

## What it does

- Pulls listings from 18 feeds, 13 Korean and 5 international. The Korean sites are Hackable, Contest Korea, Dev-Event, AI Factory, Daker, Wevity, Linkareer, Campuspick, Thinkgood and Allcon. The international ones are Devpost, Devfolio, EvalAI and Hack Club. Promotional posts and follow-to-enter giveaways get filtered out.
- Shows your schedule as a weekly timetable, a period view, a vertical calendar or a monthly calendar. Stages of the same contest are linked by a line.
- Lets you set eligibility conditions (student or general public, region, solo or team). Listings that don't match get a warning badge, or you can hide them.
- Warns you about deadlines within 3 days with a badge at the top and a Windows notification.
- Stays small. In the v2.5.0 release, `모아.exe` is about 3.7 MB and `moa-sync.exe` about 0.84 MB.
- Saves data only under `%LOCALAPPDATA%\Moa`. You can export a backup (JSON) and a calendar file (ICS).

![Moa's listing browser](docs/screenshots/discovery-feeds.png)

## Getting started

### Run the release build

Grab it from [Releases (v2.5.0)](https://github.com/wndi1130-dot/moa/releases/latest). Nothing to install.

- Executable only: [`Moa-v2.5.0-windows-x64.exe`](https://github.com/wndi1130-dot/moa/releases/latest/download/Moa-v2.5.0-windows-x64.exe)
- Full bundle (`모아.exe`, `moa-sync.exe`, and the guide): [`moa-v2.5.0-windows-x64.zip`](https://github.com/wndi1130-dot/moa/releases/latest/download/moa-v2.5.0-windows-x64.zip)
- Checksums: [`SHA256SUMS.txt`](https://github.com/wndi1130-dot/moa/releases/latest/download/SHA256SUMS.txt)

> The first time you run it, Windows SmartScreen (`Windows의 PC 보호`, "Windows protected your PC") may pop up. That's because the open-source executable isn't signed. Click **More info → Run anyway**, or build it from source as shown below.

### Build from source

You'll need Windows 10 or 11 (with the Microsoft Edge WebView2 runtime) and the Rust stable MSVC toolchain (`edition = 2024`).

```powershell
git clone https://github.com/wndi1130-dot/moa.git
cd moa
cargo test --locked
cargo build --release --locked --bins
.\target\release\contest-day.exe
```

### Use it with an agent

`moa-sync` is a command-line tool that lets an AI coding agent, or you in a terminal, read and write your application records.

```powershell
.\target\release\moa-sync.exe guide      # show the integration guide
.\target\release\moa-sync.exe contract   # show the integration contract (JSON)
.\target\release\moa-sync.exe list       # list saved application records
.\target\release\moa-sync.exe status     # record count and deadlines in the next 7 days
```

The `record` command and its input format are described in [연동안내.md](연동안내.md) (Korean). Add `--dry-run` to check the input without saving anything.

## How it works

```mermaid
flowchart LR
  F[18 public feeds] --> C[공고.rs fetch and filter]
  C --> K[disk cache]
  K --> S[local server 127.0.0.1:43781]
  S --> W[WebView2 window]
  S --> J[records.json application records]
  A[agent · moa-sync] --> J
```

The app starts a local server that only your own PC can reach, and a WebView2 window shows its pages. [docs/architecture.md](docs/architecture.md) (Korean) lists what each file does and how the security side works.

## What it won't do, and limits

- It never submits applications to organizers or registers you on outside services. The `신청하기` ("apply") button only copies a task prompt and saves a local `준비 중` ("in preparation") record.
- Dates come from each site's public posts, so they can be wrong or missing. Check against the original listing before you save.
- If you turn on worker comparison, the one public listing you picked is sent to a local AI CLI (Claude Code, DeepSeek, Antigravity), and that service may count it against your usage. Your personal calendar and application records are never sent.
- Releases and CI tests run on Windows only. The executables aren't signed.

## More

- [모아_시작하기.md](모아_시작하기.md) (Korean): first-run walkthrough, screen by screen
- [사용법.md](사용법.md) (Korean): screens and keyboard shortcuts
- [연동안내.md](연동안내.md) (Korean): `moa-sync` integration rules (the same text `moa-sync guide` prints)
- [docs/features.md](docs/features.md) (Korean): four screen previews, why I built it, feature table
- [docs/architecture.md](docs/architecture.md) (Korean): file layout and security design

## License

[MIT License](LICENSE) © 2026 wndi1130-dot

<sub>Made by [Gwijebi](https://wndi1130-dot.github.io/).</sub>
