# Current Status

Current source version: **`0.4.0`** (`VERSION`).
Last verified milestone baseline: **2026-12-10** (**M3 · Active Lattice Physics, Act Fracture Contracts, Distinct Chassis & Zero-Gun Mode**).
This document owns the current version, verified scope, and open boundaries.

## Milestone State

| Item | Recorded state |
| --- | --- |
| Source version | `0.4.0` (`VERSION`; Cargo/web package manifest versions stay `0.1.0` until `1.0` release) |
| Workspace location | `/Users/shallow/04.AI-Prism/25.Latticebreak` (`main` → `git@github.com:Shallow-dusty/latticebreak.git`, Private) |
| Last green gate | `node scripts/check.mjs release` (verified 2026-12-10) |
| WASM artifact size | `184 KB` raw / **`59.1 KB` gzip** (`wasm32-unknown-unknown +simd128`, no `SharedArrayBuffer`) |
| itch.io HTML5 ZIP | `dist/latticebreak-itch.zip` — **`510 KB`** total (includes 4 runtime CPA art assets: `424 KB`) |
| Storefront key art | `docs/storefront/itch-cover.png` (`630×500`) & `docs/storefront/social-og.png` (`1200×630`), kept out of HTML5 ZIP |
| Remote / Release | Pushed & SSH-signed on private `origin/main` + `review/m3` handoff snapshot; public visibility & itch.io launch await user confirmation |

## Verified Baseline (M3 · 2026-12-10)

| Area | Recorded result | Boundary |
| --- | --- | --- |
| Rust core & build invariants (`sim-core`) | **26/26 PASS** (`1.39s`): all 21 M2.5 invariants + `lattice_pull_herds_shards_and_bends_bullets`, `fracture_contracts_trigger_at_act_transitions_and_apply_rules`, `glass_edge_resets_snap_on_chain_and_gate`, `zero_gun_mode_fires_zero_bullets_and_accelerates_gates`, `zero_gun_mode_survivable_with_skilled_bot`; 0 external crates, 0 wall-clock calls, ABI sizes frozen (`32B/104B/12B/20B`) | Covers complete Arcade + Zero-Gun modes, active Lattice Pull physics, 4 Act Fracture Contracts, and 3 distinct Chassis playstyles |
| Headless Monte Carlo Balance (`sim-cli`) | **PASS** across 60 full 8-min runs (`9.01s`, `0` NaN / `0` panic): `Casual` 20.0% win / 181.3s survive / Lv.12.1; `Balanced` 55.0% win / 249.5s survive / Lv.17.55; `Skilled` 95.0% win / 379.7s survive / Lv.27.80 / avg max chain `979.8` | Automated bot simulation; updated live T4 GPU video capture & human feel audition scheduled in M4 |
| WebGL2 5-pass pipeline, CPA UI & Dynamic Audio (`web/`) | `tsc --noEmit` + Vite build clean (`index.js 19.62 KB` / `index.css 4.17 KB` gzip); live CDP Headless Chrome captures across Title (`/`), Act I live RMB Lattice Pull (`latticeMaxStrain = 75`, `0.05ms` WASM), Act II Singularity Well (`?contract=well`), and `ZERO-GUN` (`?mode=zerogun`, `activeBullets = 0`, `buildBits = 0`, `maxChain = 34`) verified **0 console/page/WebGL errors** | Real-hardware T4 GPU M3 highlight reel (`review/m3` → `artifacts/m3`) and itch.io Safari/Firefox iframe smoke pending in M4 |

Dated evidence records:
- [2026-12-10 M3 Active Lattice Physics, Fracture Contracts & Zero-Gun Mode Acceptance](docs/records/2026-12-10-m3-gameplay-elevation.md)
- [2026-12-09 M2.5 Hero Readability, First-Minute Loop & Monolith Boss Overhaul](docs/records/2026-12-09-m25-readability.md)
- [2026-12-09 M2 Commercial Polish, Arena Events & Dynamic Audio Acceptance](docs/records/2026-12-09-m2-commercial-polish.md)
- [2026-12-09 M1 Complete 8-Minute Playable Demo Acceptance](docs/records/2026-12-09-m1-playable-demo.md)
- [2026-12-09 Market Research, Quantitative Validation & Skeleton Baseline](docs/records/2026-12-09-market-research-and-skeleton.md)

## Open Boundaries & Next Milestone (M4)

- **Devin T4 GPU M3 Highlight Reel (`M4-A`)**: Run Devin against `review/m3` to capture a crystal-clear 1280×720 highlight reel starting with Title 3-mode selector + Act I live Lattice Pull & Phase-Snap detonation + `ZERO-GUN` mode + Singularity Well + Monolith Boss (`--orphan artifacts/m3`).
- **itch.io HTML5 Launch (`M4-B`)**: Switch `Shallow-dusty/latticebreak` public (only with explicit user confirmation), upload `dist/latticebreak-itch.zip` (`510 KB`, `SharedArrayBuffer` **OFF**) + `docs/storefront/` cover/social art, and verify Safari/Chrome/Firefox embed smoke.
- **Devin for Indie Devs (`M4-C`)**: Submit domain email + playable itch.io build + 2.5-min English gameplay & agentic workflow video to `devin.ai/gaming-credits`.

## Where to Go Next

- **Pending milestone tasks:** [ROADMAP.md](ROADMAP.md)
- **Version history:** [CHANGELOG.md](CHANGELOG.md)
- **Development & gate commands:** [docs/development.md](docs/development.md)
- **Multi-Agent fast-track workflow:** [docs/workflow.md](docs/workflow.md)
