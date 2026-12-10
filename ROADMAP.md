# Roadmap

Current baseline: [STATUS.md](STATUS.md) (`0.4.0` — M3 Modern Gameplay Elevation Complete). Completed work lives in [CHANGELOG.md](CHANGELOG.md) and `docs/records/`.

## Completed Milestones (`0.2.0-demo` → `0.4.0`)

- [x] **M1 · Full 8-Minute Playable Core Demo (`0.2.0-demo`)** — 6 enemies, 2 bosses, 3 chassis × 5 weapons × 15 modules × 8 evolutions, 60-run Monte Carlo balance gate, title screen, Codex & Endless mode.
- [x] **M2 · Commercial-Grade Visuals, Arena Events & Dynamic Audio (`0.3.0`)** — CPA storefront/title/chassis art, Dark-Prism UI overhaul, Refraction Gates & Anomaly Bounty Cores, player trails & 4-act atmosphere, 124 BPM procedural dark-synth pulse, plus verified NVIDIA Tesla T4 GPU 60.0 FPS recording (`artifacts/m2`).
- [x] **M2.5 · 0.2s Hero Readability, First-Minute Loop & Boss Presence (`0.3.1`)** — 4-layer electric-cyan hero interceptor with permanent graze halo & aim sightline, gold armed Snap ring, warm/cool enemy separation, Phase-Snap slash beam, Act I opening calibration cluster & 3-stage reactive onboarding, top-HUD Boss safety clamp + multi-layer obsidian `MONOLITH PRISM` silhouette, and `Skilled` Bot gate/bounty steering.
- [x] **M3 · Modern Gameplay Elevation (`0.4.0`)** — Active `RMB / Shift` Lattice Pull & Slingshot (`fracture.rs`) turning the elastic mesh into a shard-herding & bullet-bending weapon, Act II/III/IV 2-choice **Act Fracture Contracts** (`Static Bullet-Time`, `Mirror Boundaries`, `Singularity Core`, `Glass Protocol`), distinct Chassis playstyles (`Aether-Vortex` gravity cuts, `Glass-Edge` chain/gate Snap resets), and selectable **`ZERO-GUN`** pure-physics mode on Title Screen.

## Active P0 — M4: Devin T4 GPU M3 Highlight Reel, itch.io Launch & Gaming Credits Submission

- [ ] **M4-A · Updated Devin T4 GPU Highlight Reel (`review/m3` → `--orphan artifacts/m3`)**
  - Capture clean 1280×720 live reel showcasing Title 3-mode selector, Act I live Lattice Pull + Phase-Snap detonation, `ZERO-GUN` mode, Singularity Core contract, and composite Monolith Prism Boss.
- [ ] **M4-B · Public Release & itch.io HTML5 Publishing**
  - Switch `Shallow-dusty/latticebreak` public (requires explicit user confirmation), upload `dist/latticebreak-itch.zip` (`510 KB`, `SharedArrayBuffer` **OFF**) + `docs/storefront/` cover/social art to `itch.io`, and run Safari/Chrome/Firefox embed smoke.
- [ ] **M4-C · Devin for Indie Devs (`devin.ai/gaming-credits`) Submission**
  - Submit with custom domain email, playable itch.io URL, public Rust+WASM GitHub repo, and 2.5-min English gameplay & agentic workflow video.

## Candidate Future Features (Uncommitted)

- Tauri desktop wrapper (`PC` / `macOS`) reusing `sim-core` + `web/`.
- Shareable deterministic replay export/import (`seed + input_log.bin`).
- Meta-progression unlock tree & additional arena layouts for a Steam commercial edition.
