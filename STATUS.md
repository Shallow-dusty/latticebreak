# Current Status

Current source version: **`0.3.1`** (`VERSION`).
Last verified milestone baseline: **2026-12-09** (**M2.5 · 0.2s Hero Readability, First-Minute Onboarding & Monolith Boss Overhaul**).
This document owns the current version, verified scope, and open boundaries.

## Milestone State

| Item | Recorded state |
| --- | --- |
| Source version | `0.3.1` (`VERSION`; Cargo/web package manifest versions stay `0.1.0` until `1.0` release) |
| Workspace location | `/Users/shallow/04.AI-Prism/25.Latticebreak` (`main` → `git@github.com:Shallow-dusty/latticebreak.git`, Private) |
| Last green gate | `node scripts/check.mjs release` (verified 2026-12-09) |
| WASM artifact size | `176 KB` raw / **`55.1 KB` gzip** (`wasm32-unknown-unknown +simd128`, no `SharedArrayBuffer`) |
| itch.io HTML5 ZIP | `dist/latticebreak-itch.zip` — **`504 KB`** total (includes 4 runtime CPA art assets: `424 KB`) |
| Storefront key art | `docs/storefront/itch-cover.png` (`630×500`) & `docs/storefront/social-og.png` (`1200×630`), kept out of HTML5 ZIP |
| Remote / Release | Pushed & SSH-signed on private `origin/main`; public visibility & itch.io launch await user confirmation |

## Verified Baseline (M2.5 · 2026-12-09)

| Area | Recorded result | Boundary |
| --- | --- | --- |
| Rust core & build invariants (`sim-core`) | **21/21 PASS** (`0.12s`): all 16 M2 invariants + `boss_stays_clear_of_top_hud_band`, `opening_calibration_cluster_enables_early_chain`, `skilled_bot_interacts_with_refraction_gate` + Layer-2 hero craft & Snap slash invariants; 0 external crates, 0 wall-clock calls, ABI sizes frozen (`32B/104B/12B/20B`) | Covers complete 8-minute combat, arena events, readability, and opening choreography |
| Headless Monte Carlo Balance (`sim-cli`) | **PASS** across 60 full 8-min runs (`7.78s`, `0` NaN / `0` panic): `Casual` 10.0% win / 158.9s survive / Lv.9.8; `Balanced` 45.0% win / 241.0s survive / Lv.16.6; `Skilled` 95.0% win / 387.7s survive / Lv.28.05 / avg max chain `1,099.9` | Automated bot simulation; real human feel audition pending M3 gameplay expansion |
| WebGL2 5-pass pipeline, CPA UI & Dynamic Audio (`web/`) | `tsc --noEmit` + Vite build clean (`index.js 18.00 KB` / `index.css 3.49 KB` gzip); live headless Chrome captures across Act I (`00:09`), Act II (`02:09`), Act III (`04:08`), and Act IV Boss (`06:34`) verified 0 console/WebGL errors, 0.1s cyan hero interceptor lock-on, gold armed Snap ring, warm magenta/violet enemy separation, Phase-Snap slash beam, composite multi-layer `MONOLITH PRISM` safely clear of top HUD, and 107–123 FPS / `0.00ms` WASM | Real-hardware T4 GPU baseline previously verified on M2 (`0.3.0`, `artifacts/m2`: locked 60.0 FPS, `0.25–0.32ms` WASM, 0 errors); fresh T4 recording planned after M3 gameplay elevation |

Dated evidence records:
- [2026-12-09 M2.5 Hero Readability, First-Minute Loop & Monolith Boss Overhaul](docs/records/2026-12-09-m25-readability.md)
- [2026-12-09 M2 Commercial Polish, Arena Events & Dynamic Audio Acceptance](docs/records/2026-12-09-m2-commercial-polish.md)
- [2026-12-09 M1 Complete 8-Minute Playable Demo Acceptance](docs/records/2026-12-09-m1-playable-demo.md)
- [2026-12-09 Market Research, Quantitative Validation & Skeleton Baseline](docs/records/2026-12-09-market-research-and-skeleton.md)

## Open Boundaries & Next Milestone (M3)

- **Gameplay Depth & Physics Elevation (`M3`)**: Turn the elastic lattice from visual backdrop into active player-controlled physics (`Right-Click / Shift` Lattice Pull & bullet bend), add Act-transition **Fracture Contracts** (rule-bending mutators), differentiate Chassis playstyles (`Glass-Edge` chain/gate Snap reset, `Aether-Vortex` amplified gravity pull), and add **`ZERO-GUN`** pure-physics mode alongside `8:00 Arcade` & `Daily Seed`.
- **Launch & Devin Gaming Credits (`M4`)**: Record updated Devin T4 GPU gameplay highlight reel (starting with crisp Act I + Zero-Gun + Lattice Pull showcase), switch `Shallow-dusty/latticebreak` public (only with explicit user confirmation), publish `dist/latticebreak-itch.zip` (`SharedArrayBuffer` **OFF**) to itch.io, and submit to `devin.ai/gaming-credits`.

## Where to Go Next

- **Pending milestone tasks:** [ROADMAP.md](ROADMAP.md)
- **Version history:** [CHANGELOG.md](CHANGELOG.md)
- **Development & gate commands:** [docs/development.md](docs/development.md)
- **Multi-Agent fast-track workflow:** [docs/workflow.md](docs/workflow.md)
