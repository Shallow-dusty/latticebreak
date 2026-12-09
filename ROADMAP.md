# Roadmap

Current baseline: [STATUS.md](STATUS.md) (`0.2.0-demo` — M1 Complete). Completed work lives in [CHANGELOG.md](CHANGELOG.md) and `docs/records/`.

## Completed — M1: Full 8-Minute Playable Core Demo (`0.2.0-demo`)

- [x] **WP-01 · Enemy Archetypes & Dual-Boss State Machines** (`SwarmDrifter` Boids, `HexOrbiter`, `PrismSplitter`, `BeamLancer >=600ms`, `ShardSiphon`, `HEX-WEAVER`, 3-phase `MONOLITH PRISM`)
- [x] **WP-02 · 3 Chassis × 5 Weapons × 15 Modules × 8 Resonance Evolutions** (all active combat rules + 3 determinism/coverage tests)
- [x] **WP-03 · Skilled Bot Intelligence & Monte Carlo Balance Gate** (`sim-cli sweep --runs 20 --profile all --assert-balance`: Casual 25%, Balanced 45%, Skilled 95%)
- [x] **WP-04 · Playable Title Screen, Chassis Select, Daily Seed, Resonance Codex & Endless Mode**
- [x] **WP-05 · WebGL2 Shader Polish & Aspect-Safe 16:9 Projection** (notched Chevron, Snap-Link gold hairlines, 6-segment Boss fracture shield, fitted 16:9 aim)

## Active P0 — M2: Commercial-Grade Visuals, Arena Events & Dynamic Audio

Full autonomous sprint spec: [docs/tasks/M2-commercial-polish.md](docs/tasks/M2-commercial-polish.md)

- [ ] **M2-A · CPA Storefront & Title Key Art Integration** (`title-bg.webp`, `chassis-{0,1,2}.webp`, `itch-cover.png`, `social-og.png` generated & visually audited)
- [ ] **M2-B · Commercial-Grade UI Overhaul** (eliminate native radio forms, bespoke Dark-Prism Chassis cards with emblems, active build strip, polished upgrade cards & Codex, 10s diegetic onboarding, pause/audio controls)
- [ ] **M2-C · Combat Spectacle & Four-Act Atmosphere** (player dash ribbon/afterimages, chain-hop golden fracture web, 4-act subtle palette progression, parallax geometric void dust & depth rings, floating chain callouts)
- [ ] **M2-D · In-Arena Dynamic Mechanics** (**Refraction Gates** every ~42s that detonate on pass-through + **Anomaly Bounty Core** timed events in Act II & Act III)
- [ ] **M2-E · Dynamic Procedural Dark-Synth Pulse & Stereo Audio** (124 BPM intensity-reactive synth pulse + `StereoPannerNode` positional SFX + `[M]` mute toggle)

## P1 — Distribution & Devin for Gaming Launch

- [ ] **M3 · Live Browser & Devin T4 GPU Acceptance**
  - Switch `Shallow-dusty/latticebreak` public (user confirmation), upload `dist/latticebreak-itch.zip` + CPA cover/banner to `itch.io`, run Safari/Chrome/Firefox embed smoke, and submit 2–3 min gameplay/architecture video to `devin.ai/gaming-credits`.

## Candidate Future Features (Uncommitted)

- Tauri desktop wrapper (`PC` / `macOS`) reusing `sim-core` + `web/`.
- Shareable deterministic replay export/import (`seed + input_log.bin`).
- Optional WebGPU backend once Firefox Linux/Android exits Nightly.
