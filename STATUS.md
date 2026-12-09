# Current Status

Current source version: **`0.2.0-demo`** (`VERSION`).
Last verified milestone baseline: **2026-12-09** (**M1 · Complete 8-Minute Playable Demo**).
This document owns the current version, verified scope, and open boundaries.

## Milestone State

| Item | Recorded state |
| --- | --- |
| Source version | `0.2.0-demo` (`VERSION`; Cargo/web package manifest versions stay `0.1.0` until `1.0` release) |
| Workspace location | `/Users/shallow/04.AI-Prism/25.Latticebreak` (`main` → `git@github.com:Shallow-dusty/latticebreak.git`, Private) |
| Last green gate | `node scripts/check.mjs release` (verified 2026-12-09) |
| WASM artifact size | `160 KB` raw / **`49.9 KB` gzip** (`wasm32-unknown-unknown +simd128`, no `SharedArrayBuffer`) |
| itch.io HTML5 ZIP | `dist/latticebreak-itch.zip` — **`67 KB`** total |
| Remote / Release | Pushed & SSH-signed on private `origin/main`; public visibility & itch.io launch scheduled after M2 polish |

## Verified Baseline (M1 · 2026-12-09)

| Area | Recorded result | Boundary |
| --- | --- | --- |
| Rust core & build invariants (`sim-core`) | **14/14 PASS** (`0.12s`): ABI layout, spatial hash, 600ms lancer telegraph, siphon steal/refund, 3-phase Monolith Prism & 3× chain shield break, simultaneous death `GameOver` priority, Endless stability, all 5 weapons, all 8 Resonance Evolutions, full-matrix determinism, and Tier-3 crimson exclusivity | Covers complete M1 combat & build matrix; M2 arena events (Refraction Gates / Anomaly Bounties) pending |
| Headless Monte Carlo Balance (`sim-cli`) | **PASS** across 60 full 8-min runs (`7.89s`, `0` NaN / `0` panic): `Casual` 25.0% win / 206.7s survive; `Balanced` 45.0% win / Lv.15.2; `Skilled` 95.0% win / Lv.27.4 / avg max chain `1,130.3` | Automated bot simulation; human game-feel & audio audition still recommended before public launch |
| WebGL2 5-pass pipeline & UI (`web/`) | `tsc --noEmit` + Vite build clean; live headless Chrome captures across Title (`/`), Act III (`?bot=skilled&act=3&prestep=420`), and Act IV Boss (`?bot=skilled&act=4&prestep=180`) verified 0 console/WebGL/Shader errors, notched `Chevron`, crimson dashed telegraphs, 6-segment Boss gold shield ring, and 107–133 FPS / `0.00ms` WASM step | Title UI still uses plain native form inputs and lacks M2 dynamic dark-synth pulse music, player afterimage trails, 4-act palette shifts, and storefront/title art |

Dated evidence records:
- [2026-12-09 M1 Complete 8-Minute Playable Demo Acceptance](docs/records/2026-12-09-m1-playable-demo.md)
- [2026-12-09 Market Research, Quantitative Validation & Skeleton Baseline](docs/records/2026-12-09-market-research-and-skeleton.md)

## Open Boundaries & Next Milestone (M2)

- **Commercial Visual & UX Polish (`M2`)**: Replace native radio controls with bespoke Dark-Prism cards + CPA key art (`web/public/art/`), add player dash afterimages, chain fracture arcs, 4-act atmospheric palette progression, and diegetic onboarding.
- **In-Arena Dynamic Events (`M2`)**: Add Refraction Gates (Geometry Wars 2 Pacifism-inspired detonator gates) and timed Anomaly Bounty cores to eliminate mid-run arena monotony.
- **Dynamic Procedural Dark-Synth Audio (`M2`)**: Add layered 124 BPM procedural synth pulse (scaling with Act & Overclock multiplier) + `StereoPannerNode` positional hits + `[M]` mute / volume control.
- **Devin T4 GPU Verification & Launch (`M2` exit)**: Push `review/m2` snapshot via `scripts/devin-handoff.sh`, verify live itch.io embed on Safari/Chrome/Firefox, and prepare `devin.ai/gaming-credits` video.

## Where to Go Next

- **Pending milestone tasks:** [ROADMAP.md](ROADMAP.md) · [docs/tasks/M2-commercial-polish.md](docs/tasks/M2-commercial-polish.md)
- **Version history:** [CHANGELOG.md](CHANGELOG.md)
- **Development & gate commands:** [docs/development.md](docs/development.md)
- **Multi-Agent fast-track workflow:** [docs/workflow.md](docs/workflow.md)
