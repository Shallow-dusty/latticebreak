# Current Status

Current source version: **`0.1.0-alpha`** (`VERSION`).
Last local verification baseline: **2026-12-09** (initial architecture skeleton).
This document owns the current version, verified scope, and open boundaries.

## Milestone State

| Item | Recorded state |
| --- | --- |
| Source version | `0.1.0-alpha` (`VERSION`, `Cargo.toml`, `web/package.json`) |
| Workspace location | `/Users/shallow/04.AI-Prism/25.Latticebreak` (`main` → `git@github.com:Shallow-dusty/latticebreak.git`, initially Private) |
| Last green gate | `node scripts/check.mjs release` (verified 2026-12-09) |
| WASM artifact size | `120 KB` raw / **`34.6 KB` gzip** (`wasm32-unknown-unknown +simd128`, no `SharedArrayBuffer`) |
| itch.io HTML5 ZIP | `dist/latticebreak-itch.zip` — **`48 KB`** total (5 files) |
| Remote / Release | Private GitHub remote initialized (`Shallow-dusty/latticebreak`); public visibility & itch.io upload await milestone completion |

## Verified Baseline

| Area | Recorded result | Boundary |
| --- | --- | --- |
| Rust core invariants (`sim-core`) | 5/5 tests pass (`protocol_abi_sizes`, `deterministic_replay_bit_exact`, `warping_lattice_extreme_stress_zero_nan`, `spatial_hash_exact_radius_coverage`, `chain_detonation_percolates_and_respects_64_cap`) | Covers skeleton engine contracts; full 6-enemy AI & 8-evolution combat behaviors are pending (`WP-01`, `WP-02`) |
| Headless QA CLI (`sim-cli`) | `replay-check` deterministic bit-exact PASS; `sweep --runs 10` completes in ~570 ms | Skeleton has starter Prism Lance only, so bots do not yet reach 8:00 Boss clear (`WP-03` balance gate pending) |
| WebGL2 5-pass pipeline (`web/`) | `tsc --noEmit` + Vite production build clean; headless Chrome live capture (`?bot=skilled&act=3&prestep=320`) verified 0 shader/WebGL/JS errors, warped 64×36 lattice, all SDF shapes, Dual-Kawase Bloom, and HUD | Audio synthesis (`SynthAudio`) compiled cleanly and typechecked, not yet manually auditioned with live speaker playback |
| Quantitative design math | 60Hz Python simulation verified 2.09 MB static WASM RAM, 418.2 KB/frame peak 10k upload, anti-snowball XP curve, and 3-profile balance corridor | Model-level verification; requires `sim-cli --assert-balance` validation once `WP-01`–`WP-03` land |

Dated evidence record:
- [2026-12-09 Market Research, Quantitative Validation & Skeleton Baseline](docs/records/2026-12-09-market-research-and-skeleton.md)

## Open Boundaries & Pending Work

- **Enemy & Boss AI depth (`WP-01`)**: Distinct state machines for `HexOrbiter`, `BeamLancer` (`>=600ms` telegraph + dash), `ShardSiphon` (shard stealing), `HEX-WEAVER`, and 3-phase `MONOLITH PRISM` are scaffolded in `entities.rs` / `director.rs` / `render_pack.rs` and await detailed implementation in `world.rs`.
- **Full Build Matrix (`WP-02`)**: All 3 Chassis, 5 Weapons, 15 Modules, and 8 Resonance Evolutions have frozen IDs and upgrade rolling in `builds.rs` + `codexData.ts`; only Rank-1+ `Prism Lance` firing and radius/damage multipliers are wired in the skeleton.
- **Balance Gate & Bot Upgrade (`WP-03`)**: `sim-cli --assert-balance` (Balanced 40–65% win rate, Skilled >=75%) unlocks after `WP-01` and `WP-02`.
- **Frontend UI & Storefront Art (`WP-04`, `WP-05`)**: Title screen, Chassis selector, Daily Seed mode, full Resonance Codex modal, aspect-ratio letterbox mouse mapping, and optional CPA storefront key art (`docs/art-brief.md`) remain pending.
- **Devin T4 GPU Real-Host Verification (`WP-06`)**: Deferred until vertical slice + `WP-01`–`WP-05` are complete and user approves remote fork/repo creation.

## Where to Go Next

- **Pending work packages:** [ROADMAP.md](ROADMAP.md)
- **Active task specs for GPT/Sol:** [docs/tasks/WP-01-enemies-and-bosses.md](docs/tasks/WP-01-enemies-and-bosses.md), [docs/tasks/WP-02-weapons-modules-evolutions.md](docs/tasks/WP-02-weapons-modules-evolutions.md)
- **Development & gate commands:** [docs/development.md](docs/development.md)
- **Multi-Agent workflow:** [docs/workflow.md](docs/workflow.md)
