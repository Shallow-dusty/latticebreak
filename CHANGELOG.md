# Changelog

All notable project milestones are recorded here. Pending items live in [ROADMAP.md](ROADMAP.md); current verified boundaries live in [STATUS.md](STATUS.md).

## [0.3.0] — 2026-12-09 (Milestone M2 · Commercial Polish, Arena Events & Dynamic Audio)

### Added
- **In-Arena Dynamic Events (`arena_events.rs`)**: Added Geometry Wars 2-inspired **Refraction Gates** (dual-pylon prism bridges that detonate on pass-through, clearing nearby bullets, warping the lattice, showering 14 shards, and boosting Overclock) and timed **Anomaly Bounty Cores** (Act II & Act III high-value targets with 2.5× chain vulnerability and instant upgrade rewards).
- **Combat Spectacle & Four-Act Atmosphere (`trails.rs`, `shaders.ts`, `gl2Renderer.ts`)**: Added player motion/Phase-Snap afterimage ribbons, chain-hop golden fracture web arcs, four-act atmospheric color grading (`uAct` / `uTime`), parallax architectural depth rings, and non-intrusive event banners.
- **CPA Key Art & Storefront Assets**: Generated and visually audited Dark Prism Brutalism artwork (`web/public/art/title-bg.jpg`, `chassis-{0,1,2}.jpg` totaling `424 KB` runtime; `docs/storefront/itch-cover.png` `630×500` and `social-og.png` `1200×630` excluded from HTML5 ZIP).
- **Commercial-Grade UI Overhaul (`polish.css`, `launch.ts`, `hud.ts`)**: Eliminated all native `<input type="radio">` controls in favor of asymmetric Dark-Prism Chassis cards with glowing crests, segmented `8:00 Arcade` / `Daily Seed` toggle, 12-second human onboarding hint, slim bottom active-build strip (`sim_build_bits`), `[Esc]` pause dialog with Master/Music volume sliders, and `[M]` mute toggle.
- **Dynamic Procedural Dark-Synth Audio (`synthAudio.ts`)**: Added zero-asset 124 BPM D-minor procedural synth pulse scaling across Act & Overclock intensity (with 350 Hz low-pass ducking on menus/pause) plus `StereoPannerNode` positional SFX.
- **Regression Coverage & Gate Updates**: Added `refraction_gate_spawns_and_detonates_on_pass` and `anomaly_bounty_core_grants_reward_on_kill` (`16/16` tests passing), re-verified 60-run Monte Carlo balance (`Casual 25%`, `Balanced 65%`, `Skilled 95%`, `0` NaN), and packaged `501 KB` itch.io HTML5 ZIP (`53.3 KB` gzip WASM).

## [0.2.0-demo] — 2026-12-09 (Milestone M1 · Complete 8-Minute Playable Demo)

### Added
- **Full Enemy & Dual-Boss Ecology (`WP-01`)**: Boids separation on `SwarmDrifter`, standoff kiting + 550ms charge on `HexOrbiter`, `>=600ms` locked dashed telegraph + `950 px/s` lance dash on `BeamLancer`, shard-stealing vortex + HP/size growth + 150% drop refund on `ShardSiphon`, `HEX-WEAVER` mid-boss, and 3-phase `MONOLITH PRISM` final boss with 3× chain-vulnerable fracture shield.
- **Complete Build Matrix (`WP-02`)**: All 3 Chassis (`Vectra01`, `AetherVortex`, `GlassEdge`), 5 Weapons (`Prism Lance`, `Orbit Saw`, `Arc Whip`, `Pulse Mortar`, `Flak Scatter`), 15 Transformative Modules (`101..115`), and 8 Resonance Evolutions (`201..208`) wired in `crates/sim-core/src/combat.rs` and `world.rs`.
- **Monte Carlo Balance Gate (`WP-03`)**: Upgraded `bot.rs` and added `sim-cli sweep --runs 20 --profile all --assert-balance` enforced inside `node scripts/check.mjs release` (`Casual 25%`, `Balanced 45%`, `Skilled 95%`, `0` NaN).
- **Playable Title & Endless Loop (`WP-04`)**: Title screen (`web/src/ui/launch.ts`) with Chassis selector, `8:00 Arcade` / `Daily Seed` toggle, collapsible Resonance Codex (`[C]`), floating chain combo callout, and `sim_enter_endless()` Victory continuation.
- **WebGL2 Shader & Viewport Polish (`WP-05`)**: Sharpened notched `Chevron` SDF, bounded golden Snap-Link hairlines, 6-segment Boss fracture shield ring, tuned `ShardSiphon` bloom, and 16:9 aspect-preserving mouse projection.
- **Fast-Track Own-Repo Workflow**: Updated `AGENTS.md` and `docs/workflow.md` for autonomous milestone sprints + coordinator checkpoint sign-off.

## [0.1.0-alpha] — 2026-12-09

### Added
- Initialized standalone repository at `/Users/shallow/04.AI-Prism/25.Latticebreak` with pure deterministic Rust `sim-core`, raw `extern "C"` `+simd128` `sim-wasm`, headless `sim-cli`, 5-pass WebGL2 renderer, zero-asset Web Audio synthesizer, `scripts/check.mjs`, and `scripts/devin-handoff.sh`.
