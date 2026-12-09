# Current Status

Current source version: **`0.3.0`** (`VERSION`).
Last verified milestone baseline: **2026-12-09** (**M2 · Commercial Visual Polish, Arena Events, CPA Art & Dynamic Audio**).
This document owns the current version, verified scope, and open boundaries.

## Milestone State

| Item | Recorded state |
| --- | --- |
| Source version | `0.3.0` (`VERSION`; Cargo/web package manifest versions stay `0.1.0` until `1.0` release) |
| Workspace location | `/Users/shallow/04.AI-Prism/25.Latticebreak` (`main` → `git@github.com:Shallow-dusty/latticebreak.git`, Private) |
| Last green gate | `node scripts/check.mjs release` (verified 2026-12-09) |
| WASM artifact size | `172 KB` raw / **`53.3 KB` gzip** (`wasm32-unknown-unknown +simd128`, no `SharedArrayBuffer`) |
| itch.io HTML5 ZIP | `dist/latticebreak-itch.zip` — **`501 KB`** total (includes 4 runtime CPA art assets: `424 KB`) |
| Storefront key art | `docs/storefront/itch-cover.png` (`630×500`) & `docs/storefront/social-og.png` (`1200×630`), kept out of HTML5 ZIP |
| Remote / Release | Pushed & SSH-signed on private `origin/main` + `review/m2` handoff snapshot; public visibility & itch.io launch await user confirmation |

## Verified Baseline (M2 · 2026-12-09)

| Area | Recorded result | Boundary |
| --- | --- | --- |
| Rust core & build invariants (`sim-core`) | **16/16 PASS** (`0.12s`): all 14 M1 invariants + `refraction_gate_spawns_and_detonates_on_pass` + `anomaly_bounty_core_grants_reward_on_kill`, player afterimage ribbon & chain fracture arcs, 0 external crates, 0 wall-clock calls, ABI sizes frozen (`32B/104B/12B/20B`) | Covers complete 8-minute combat, arena events & build matrix |
| Headless Monte Carlo Balance (`sim-cli`) | **PASS** across 60 full 8-min runs (`8.89s`, `0` NaN / `0` panic): `Casual` 25.0% win / 182.1s survive / Lv.11.6; `Balanced` 65.0% win / 311.7s survive / Lv.22.15; `Skilled` 95.0% win / 405.9s survive / Lv.29.2 / avg max chain `1,207.9` | Automated bot simulation; human audition & live Devin T4 GPU video capture scheduled in M3 |
| WebGL2 5-pass pipeline, CPA UI & Dynamic Audio (`web/`) | `tsc --noEmit` + Vite build clean (`index.js 16.98 KB` / `index.css 3.33 KB` gzip); live headless Chrome captures across Title (`/`), Act II (`?bot=skilled&act=2&prestep=540`), Act III (`?bot=skilled&act=3&prestep=540`), and Act IV Boss (`?bot=skilled&act=4&prestep=240`) verified 0 console/WebGL/Shader/404 errors, bespoke dark-prism Chassis cards (0 native radios), CPA monolith & chassis emblems, Refraction Gates, player trails, 4-act atmosphere, active build strip, and 107–118 FPS / `0.00ms` WASM | Real-hardware audio/video recording (Devin T4 GPU) and Safari/Firefox itch.io iframe smoke pending in M3 |

Dated evidence records:
- [2026-12-09 M2 Commercial Polish, Arena Events & Dynamic Audio Acceptance](docs/records/2026-12-09-m2-commercial-polish.md)
- [2026-12-09 M1 Complete 8-Minute Playable Demo Acceptance](docs/records/2026-12-09-m1-playable-demo.md)
- [2026-12-09 Market Research, Quantitative Validation & Skeleton Baseline](docs/records/2026-12-09-market-research-and-skeleton.md)

## Open Boundaries & Next Milestone (M3)

- **Devin T4 GPU Live Verification & Gameplay Reel (`M3-A`)**: Run Devin against `review/m2` to record a clean 1280×720 live WebGL2 gameplay highlight reel (Title + Act II Refraction Gate + Act III Combat + Act IV Monolith Boss) and upload artifacts to `--orphan artifacts/m2`.
- **itch.io HTML5 Launch (`M3-B`)**: Switch `Shallow-dusty/latticebreak` public (only after explicit user confirmation), upload `dist/latticebreak-itch.zip` (`501 KB`, with `SharedArrayBuffer` **OFF**) + `docs/storefront/` cover/social art, and run Safari/Chrome/Firefox embed smoke.
- **Devin for Indie Devs Application (`M3-C`)**: Submit playable itch.io build + gameplay/architecture video to `devin.ai/gaming-credits`.

## Where to Go Next

- **Pending milestone tasks:** [ROADMAP.md](ROADMAP.md)
- **Version history:** [CHANGELOG.md](CHANGELOG.md)
- **Development & gate commands:** [docs/development.md](docs/development.md)
- **Multi-Agent fast-track workflow:** [docs/workflow.md](docs/workflow.md)
