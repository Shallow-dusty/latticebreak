# Changelog

All notable project milestones are recorded here. Pending items live in [ROADMAP.md](ROADMAP.md); current verified boundaries live in [STATUS.md](STATUS.md).

## [0.4.0] — 2026-12-10 (Milestone M3 · Active Lattice Physics, Fracture Contracts & Zero-Gun Mode)

### Added & Improved
- **Active Lattice Pull & Slingshot (`fracture.rs`, `input.ts`, `render_pack.rs`, `synthAudio.ts`)**: Added `INPUT_PULL = 1 << 3` (hold Right-Click or `Shift`; `Space` remains `Phase-Snap`), creating a live elastic gravity well within `320px` that implodes the `WarpingLattice`, herds shards into dense bomb clusters, pulls light enemies, bends enemy bullets without accelerating them, and triggers a slingshot snap-back shockwave + `AudioEventKind::LatticePull = 13` on release; rendered with a Layer-2 cyan tether beam, counter-rotating cursor rings, and bottom `PULL` energy bar.
- **Act-Transition Fracture Contracts (`fracture.rs`, `hud.ts`, `codexData.ts`)**: Added 2-choice arena-rule mutations at Act II/III/IV transitions reusing `GamePhase::LevelUp` + `UpgradeChoice(kind = 3)` with zero ABI breakage (`301 STATIC BULLET-TIME`, `302 MIRROR BOUNDARIES`, `303 SINGULARITY CORE`, `304 GLASS PROTOCOL`), exposed via `sim_contract_bits()` and `?contract=time|mirror|well|glass`, with sleek bottom contract badges (`TIME` / `MIRROR` / `WELL` / `GLASS`).
- **Distinct Chassis Playstyles (`builds.rs`, `fracture.rs`, `world.rs`)**: `Aether-Vortex` gains `+40%` pull radius / `+55%` pull force / `+50%` pull energy + slicing damage from high-speed herded shards; `Glass-Edge` instantly resets `Phase-Snap` cooldown on any `>= 4` shard chain or Refraction Gate shatter.
- **Selectable `ZERO-GUN` Pure-Physics Mode (`world.rs`, `arena_events.rs`, `launch.ts`, `main.ts`)**: Added `RunMode::ZeroGun` (`sim_set_run_mode`, `?mode=zerogun`) as a 3rd Title Screen mode pill (`8:00 ARCADE · ZERO-GUN · DAILY SEED`), disabling all guns & gun upgrades while accelerating Refraction Gates (up to 3 active), spawning ambient shard pods, boosting Lattice Pull, and adapting `Skilled` Bot steering.
- **Verification**: Expanded Rust test suite to **26/26 PASS**, verified 60-run Monte Carlo balance (`Casual 20%`, `Balanced 55%`, `Skilled 95%`, `0` NaN), `59.1 KB` gzip WASM, `510 KB` itch.io ZIP, and 4-scene live CDP Chrome captures with `0` console/page/WebGL errors.

## [0.3.1] — 2026-12-09 (Milestone M2.5 · Readability, First-Minute Loop & Boss Presence)

### Added & Improved
- **0.1s Hero Lock-On & Warm/Cool Visual Separation (`config.rs`, `render_pack.rs`, `shaders.ts`)**: Upgraded the player from a single 13px diamond to a 4-layer electric-cyan interceptor (permanent `PLAYER_GRAZE_R` tactical halo, forward `Chevron` hull with white core, 5.5px hitbox dot, and Layer-2 58px aim sightline); made Snap ring turn molten gold when shards are armed and shrink smoothly during cooldown; shifted `PrismSplitter` / `ShardSiphon` to saturated magenta/violet so enemies never wash out white against the player.
- **Core Loop Visual Storytelling (`trails.rs`, `render_pack.rs`, `world.rs`)**: Brightened and elongated friendly bolts; added an 18-tick Layer-2 **Phase-Snap Slash Beam** connecting dash origin to destination (gold when detonating, cyan when repositioning) plus intensified golden Snap-Link previews for `>= 4` shard clusters.
- **First-20-Second "Aha!" Loop (`world.rs`, `arena_events.rs`, `hud.ts`)**: Added an opening `tick == 12` lattice pulse wave, compact Act I calibration drifter clusters at `1.5s` and `5.0s`, moved the first Refraction Gate to `0:16` (`960 ticks`), and upgraded human onboarding to a 3-stage reactive prompt (`collect` → gold pulsing `linked` → `confirmed` only after achieving `maxChainRecord >= 6`, `45s` fallback).
- **Boss Top-HUD Clamp, Composite Silhouette & Bot Gate Steering (`world.rs`, `render_pack.rs`, `bot.rs`)**: Clamped `MidBossHexWeaver` and `FinalBossMonolith` strictly below the top HUD band (`y >= 210.0`), layered 3 counter-rotating obsidian/crimson/gold plates inside `FinalBossMonolith`'s 6-segment shield ring, and taught `Skilled` Bot safe Refraction Gate & Anomaly Bounty steering.
- **Verification**: Expanded Rust test suite to **21/21 PASS**, verified 60-run Monte Carlo balance (`Casual 10%`, `Balanced 45%`, `Skilled 95%`, `0` NaN), `55.1 KB` gzip WASM, `504 KB` itch.io ZIP, and 4-scene live Chrome visual captures.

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
