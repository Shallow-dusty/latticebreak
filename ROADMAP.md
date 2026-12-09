# Roadmap

Current baseline: [STATUS.md](STATUS.md). Completed work belongs in [CHANGELOG.md](CHANGELOG.md) and dated records under `docs/records/`.

## P0 — Core Gameplay Vertical Slice → Complete 8-Minute Arcade Loop

- [ ] **WP-01 · Enemy Archetypes & Dual-Boss State Machines** ([task spec](docs/tasks/WP-01-enemies-and-bosses.md))
  - Boids separation for `SwarmDrifter`; standoff kiting + 6-way rings for `HexOrbiter`; `>=600ms` dashed telegraph + `950 px/s` lance dash for `BeamLancer`; shard-stealing vortex & 150% drop for `ShardSiphon`; 3-pylon `HEX-WEAVER` mid-boss; 3-phase `MONOLITH PRISM` final boss.
- [ ] **WP-02 · 3 Chassis × 5 Weapons × 15 Modules × 8 Resonance Evolutions** ([task spec](docs/tasks/WP-02-weapons-modules-evolutions.md))
  - Wire full combat mechanics for `Prism Lance`, `Orbit Saw`, `Arc Whip`, `Pulse Mortar`, `Flak Scatter`, all 15 transformative modules, and all 8 Resonance Evolutions (`201..208`).
- [ ] **WP-03 · Skilled Bot Intelligence & Monte Carlo Balance Gate**
  - Upgrade `bot.rs` (`ShardSiphon` priority, `BeamLancer` ray avoidance, cluster herding) and add `sim-cli sweep --assert-balance` enforcing Balanced `40–65%` win rate, Skilled `>=75%` win rate, `0` panics / `0` NaN.

## P1 — Frontend Polish, Visual Juice, CPA Art & itch.io Launch

- [ ] **WP-04 · Title Screen, Chassis Select, Daily Seed & In-Game Resonance Codex**
  - Pre-start title overlay, chassis unlock persistence (`localStorage`), `YYYYMMDD` Daily Seed toggle, full collapsible Resonance Codex viewer, Victory → Endless Overclock transition, floating chain-combo callout.
- [ ] **WP-05 · WebGL2 Shader Polish & Aspect-Safe Input Mapping**
  - Subtle golden Snap-Link hairlines between armed shards inside `snap_radius`, segmented Boss fracture-shield ring rendering (`aux_param`), refined `Chevron` & `Siphon` bloom tuning, and 16:9 aspect-preserving mouse coordinate projection.
- [ ] **WP-06 · Storefront Art (CPA), itch.io Package & Devin T4 GPU Verification**
  - Generate storefront/title art per [docs/art-brief.md](docs/art-brief.md); verify `./scripts/pack-itch.sh` and live Safari/Chrome/Firefox embed; run Devin T4 GPU visual verification via `scripts/devin-handoff.sh` and capture `devin.ai/gaming-credits` materials.

## Candidate Future Features (Uncommitted)

- Tauri desktop wrapper (`PC` / `macOS`) reusing the exact `sim-core` crate and `web/` bundle.
- Compact deterministic replay file export/import (`seed + input_log.bin`, ~4 KB/run).
- Optional WebGPU compute/instancing backend once Firefox Linux/Android exits Nightly.
