# Roadmap

Current baseline: [STATUS.md](STATUS.md) (`0.3.1` — M2.5 Readability & First-Minute Loop Complete). Completed work lives in [CHANGELOG.md](CHANGELOG.md) and `docs/records/`.

## Completed Milestones (`0.2.0-demo` → `0.3.1`)

- [x] **M1 · Full 8-Minute Playable Core Demo (`0.2.0-demo`)** — 6 enemies, 2 bosses, 3 chassis × 5 weapons × 15 modules × 8 evolutions, 60-run Monte Carlo balance gate, title screen, Codex & Endless mode.
- [x] **M2 · Commercial-Grade Visuals, Arena Events & Dynamic Audio (`0.3.0`)** — CPA storefront/title/chassis art, Dark-Prism UI overhaul, Refraction Gates & Anomaly Bounty Cores, player trails & 4-act atmosphere, 124 BPM procedural dark-synth pulse, plus verified NVIDIA Tesla T4 GPU 60.0 FPS recording (`artifacts/m2`).
- [x] **M2.5 · 0.2s Hero Readability, First-Minute Loop & Boss Presence (`0.3.1`)** — 4-layer electric-cyan hero interceptor with permanent graze halo & aim sightline, gold armed Snap ring, warm/cool enemy separation, Phase-Snap slash beam, Act I opening calibration cluster & 3-stage reactive onboarding, top-HUD Boss safety clamp + multi-layer obsidian `MONOLITH PRISM` silhouette, and `Skilled` Bot gate/bounty steering.

## Active P0 — M3: Modern Gameplay Elevation (Active Lattice Physics, Rule Mutators & Zero-Gun Mode)

- [ ] **M3-A · Active Lattice Pull / Slingshot (`Right-Click` / `Shift`)** — Pull elastic lattice wells around cursor to herd shards & light enemies together and bend nearby enemy bullets along lattice slope, setting up explosive `Phase-Snap` chains.
- [ ] **M3-B · Act-Transition Fracture Contracts (Rule-Bending Mutators)** — 2-choice arena-rule mutations at Act II / III / IV (`Static Bullet-Time`, `Mirror Walls`, `Center Gravity Well`, `Glass Protocol`).
- [ ] **M3-C · Distinct Chassis Playstyles** — `Glass-Edge` resets Phase-Snap on `>= 4` chain or Gate shatter; `Aether-Vortex` amplifies Lattice Pull radius & force.
- [ ] **M3-D · `ZERO-GUN` Pure-Physics Selectable Mode** — Optional mode on Title Screen (`8:00 ARCADE` / `ZERO-GUN` / `DAILY SEED`) disabling all guns for pure Lattice Pull + Refraction Gate + Shard Chain gameplay.

## P1 — M4: Live Devin T4 Recording, itch.io Launch & Gaming Credits Submission

- [ ] **M4-A · Updated Devin T4 GPU Highlight Reel** (`review/m3` → `--orphan artifacts/m3`, showcasing Act I aha-moment, Lattice Pull, Zero-Gun, Fracture Contracts, and Monolith Boss).
- [ ] **M4-B · Public Release & itch.io HTML5 Publishing** (requires explicit user confirmation before switching `Shallow-dusty/latticebreak` public; upload `dist/latticebreak-itch.zip` with `SharedArrayBuffer` **OFF** + `docs/storefront/` art).
- [ ] **M4-C · Devin for Indie Devs (`devin.ai/gaming-credits`) Submission** (domain email + playable itch.io link + 2.5-min English gameplay & agentic workflow video).

## Candidate Future Features (Uncommitted)

- Tauri desktop wrapper (`PC` / `macOS`) reusing `sim-core` + `web/`.
- Shareable deterministic replay export/import (`seed + input_log.bin`).
- Meta-progression unlock tree & additional arena layouts for a Steam commercial edition.
