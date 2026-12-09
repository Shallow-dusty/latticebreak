# Roadmap

Current baseline: [STATUS.md](STATUS.md) (`0.3.0` — M2 Commercial Polish Complete). Completed work lives in [CHANGELOG.md](CHANGELOG.md) and `docs/records/`.

## Completed — M1: Full 8-Minute Playable Core Demo (`0.2.0-demo`)

- [x] **WP-01 · Enemy Archetypes & Dual-Boss State Machines** (`SwarmDrifter` Boids, `HexOrbiter`, `PrismSplitter`, `BeamLancer >=600ms`, `ShardSiphon`, `HEX-WEAVER`, 3-phase `MONOLITH PRISM`)
- [x] **WP-02 · 3 Chassis × 5 Weapons × 15 Modules × 8 Resonance Evolutions** (all active combat rules + 3 determinism/coverage tests)
- [x] **WP-03 · Skilled Bot Intelligence & Monte Carlo Balance Gate** (`sim-cli sweep --runs 20 --profile all --assert-balance`)
- [x] **WP-04 · Playable Title Screen, Chassis Select, Daily Seed, Resonance Codex & Endless Mode**
- [x] **WP-05 · WebGL2 Shader Polish & Aspect-Safe 16:9 Projection** (notched Chevron, Snap-Link gold hairlines, 6-segment Boss fracture shield, fitted 16:9 aim)

## Completed — M2: Commercial-Grade Visuals, Arena Events & Dynamic Audio (`0.3.0`)

Spec: [docs/tasks/M2-commercial-polish.md](docs/tasks/M2-commercial-polish.md) · Record: [docs/records/2026-12-09-m2-commercial-polish.md](docs/records/2026-12-09-m2-commercial-polish.md)

- [x] **M2-A · CPA Storefront & Title Key Art Integration** (`title-bg.jpg`, `chassis-{0,1,2}.jpg` in `web/public/art/`, `itch-cover.png`, `social-og.png` in `docs/storefront/`, all visually audited)
- [x] **M2-B · Commercial-Grade UI Overhaul** (zero native radio inputs, bespoke Dark-Prism Chassis cards with emblems, active build strip, polished upgrade cards & Codex, 12s diegetic onboarding, `[Esc]` pause dialog & audio sliders)
- [x] **M2-C · Combat Spectacle & Four-Act Atmosphere** (player dash ribbon/afterimages, chain-hop golden fracture arcs, 4-act subtle atmospheric palette progression, depth rings & event callout banners)
- [x] **M2-D · In-Arena Dynamic Mechanics** (**Refraction Gates** that detonate on pass-through + **Anomaly Bounty Core** timed events in Act II & Act III, verified with regression tests and 60-run Monte Carlo sweep)
- [x] **M2-E · Dynamic Procedural Dark-Synth Pulse & Stereo Audio** (124 BPM intensity-reactive synth pulse + `StereoPannerNode` positional SFX + `[M]` mute toggle)

## Active P0 — M3: Live Devin T4 GPU Recording, itch.io Embed & Gaming Credits Launch

- [ ] **M3-A · Devin T4 GPU Gameplay Reel & Verification**
  - Push `review/m2` via `scripts/devin-handoff.sh`, have Devin verify live WebGL2 rendering + record a 1280×720 highlight reel into `--orphan artifacts/m2`, and pull & audit artifacts locally.
- [ ] **M3-B · Public Release & itch.io HTML5 Publishing**
  - Switch `Shallow-dusty/latticebreak` public (requires explicit user confirmation), upload `dist/latticebreak-itch.zip` (`501 KB`, `SharedArrayBuffer` **OFF**) + `docs/storefront/` cover/social art to `itch.io`, and run Safari/Chrome/Firefox embed smoke.
- [ ] **M3-C · Devin for Indie Devs (`devin.ai/gaming-credits`) Submission**
  - Package itch.io playable link + 2-minute live gameplay & deterministic architecture showcase video.

## Candidate Future Features (Uncommitted)

- Tauri desktop wrapper (`PC` / `macOS`) reusing `sim-core` + `web/`.
- Shareable deterministic replay export/import (`seed + input_log.bin`).
- Optional WebGPU backend once Firefox Linux/Android exits Nightly.
