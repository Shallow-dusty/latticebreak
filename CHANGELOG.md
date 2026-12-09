# Changelog

All notable project milestones are recorded here. Pending items live in [ROADMAP.md](ROADMAP.md); current verified boundaries live in [STATUS.md](STATUS.md).

## [0.1.0-alpha] — 2026-12-09

### Added
- Initialized standalone repository at `/Users/shallow/04.AI-Prism/25.Latticebreak`.
- Pure deterministic zero-dependency Rust simulation workspace (`crates/sim-core`, `crates/sim-wasm`, `crates/sim-cli`):
  - Fixed pre-allocated SoA pools (`2.09 MB` static RAM, `16,384` GPU instance cap), `Xoshiro256++` PRNG, Counting-Sort `40×24` spatial hash, stability-clamped `64×36` Geometry Wars warping lattice, and `O(64)/tick` 2-tick staggered chain detonation engine.
  - Declarative build registry (`3` Chassis, `5` Weapons, `15` Modules, `8` Resonance Evolutions) and 4-Act 8-minute wave director.
  - Raw `extern "C"` zero-copy WASM bridge (`+simd128`, `34.6 KB` gzip, no `SharedArrayBuffer`) and headless Monte Carlo QA CLI (`smoke`, `replay-check`, `sweep`).
- Zero-runtime-dependency TypeScript frontend (`web/`):
  - 5-pass WebGL2 pipeline (strain-colored lattice, single-call 9-shape 2D SDF uber-shader, 3-level Dual-Kawase Bloom, ACES Filmic + trauma chromatic aberration).
  - Zero-asset Web Audio synthesizer (3 buses, `DynamicsCompressorNode`, 32-voice pool, 35ms retrigger guard, D-minor pentatonic chain arpeggio).
  - Slim `<=6%` HUD, Level-Up 3-card Resonance Codex hint overlay, URL automation flags (`?bot=&act=&prestep=&seed=&hud=`), and `window.__LATTICE_DEBUG__`.
- Shared gate runner (`scripts/check.mjs`), WASM/itch.io packaging scripts, Devin dual-branch handoff script, architecture & workflow documentation, ADR-0001, CPA art brief, and `WP-01` / `WP-02` GPT task specifications.
