# latticebreak M2 — WebGL2 GPU verification & highlight reel

- Code: `review/m2` @ `511ee32b76c7bd0a08a66865bcb7bb9148f4eefc` (verified with `git rev-parse HEAD`; no code changes made)
- Captured: 2026-12-09, Devin session https://app.devin.ai/sessions/78d2a2b472ae4bd3bcf1f348ce6113e9
- Toolchain: Node v20.20.2, rustup target `wasm32-unknown-unknown`, Playwright 1.57.0 Chromium (chromium-1228), ffmpeg/libx264

## Renderer (hardware GPU)

- `gl.getParameter(gl.RENDERER)`: `WebKit WebGL` · `gl.VERSION`: `WebGL 2.0 (OpenGL ES 3.0 Chromium)`
- `UNMASKED_RENDERER_WEBGL`: **`ANGLE (NVIDIA, Vulkan 1.4.312 (NVIDIA Tesla T4 (0x00001EB8)), NVIDIA)`**
- NVIDIA driver 580.196.07 installed for this session only (blueprint untouched). Chromium ran headed on Xvfb `:0` with `--use-gl=angle --use-angle=vulkan` (headless Vulkan had no WebGL2; EGL/GL paths fell back to llvmpipe).
- `gl.getError()` = 0 and `isContextLost()` = false after every scene.

## Release gate — `node scripts/check.mjs release`: ALL PASSED

Rust workspace tests (16 passed) · TS strict typecheck · WASM +simd128 build (raw 172 KB, gzip 53.3 KB) · bit-exact replay-check (6000 ticks, digest `335cd59999b268c1`) · 10-run skilled sweep (10/10 wins) · balance corridors 20 seeds × 3 profiles (Casual 20%, Balanced 70%, Skilled 100%, all pass) · Vite build · itch.io ZIP 501 KB < 1800 KB.

## Runtime error counts (all scenes, incl. title)

| Console errors | Console warnings | Uncaught page errors | WebGL/shader/program errors | Failed requests | HTTP ≥ 400 |
|---|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 | 0 |

Shader compile / program link status was hooked; none failed.

## Performance (telemetry every 2 s, first warm-up sample dropped)

| Scene | Samples | FPS p50 | FPS p95 | FPS min | wasmSimMs p50 | wasmSimMs p95 | Max enemies | Max GPU instances | Max chain |
|---|---|---|---|---|---|---|---|---|---|
| Act II (seed 20261209) | 7 | 60.0 | 60.0 | 60.0 | 0.264 | 0.311 | 145 | 434 | 157 |
| Act II alt (seed 20261261) | 6 | 60.0 | 60.0 | 59.9 | 0.239 | 0.282 | 137 | 349 | 231 |
| Act III (seed 20261209) | 7 | 60.0 | 60.0 | 58.9 | 0.319 | 0.350 | 243 | 1448 | 331 |
| Act III alt (seed 20261218, prestep 2900) | 8 | 60.0 | 60.0 | 60.0 | 0.268 | 0.404 | 206 | 649 | 891 |
| Act IV boss (seed 20261209) | 12 | 60.0 | 60.0 | 60.0 | 0.251 | 0.369 | 254 | 1196 | 443 |

FPS is pinned at the 60 Hz vsync cap on the T4. For comparison, a SwiftShader software-rendering rehearsal ran at p50 34–37 FPS with the same zero error counts.

## Reel — `reel-m2-720p.mp4` (1280×720, H.264 High, yuv420p, 30 fps, 83.4 s, 16.6 MB)

| Time | Scene | URL |
|---|---|---|
| 0:00–0:07 | Title: CPA monolith art, all 3 chassis cards clicked, Resonance Codex opened and closed with `KeyC` | `/` |
| 0:07–0:22 | Act II, requested seed | `/?bot=skilled&seed=20261209&act=2&prestep=540&hud=telemetry` |
| 0:22–0:33 | Act II **supplemental seed**: Refraction Gate detonation | `/?bot=skilled&seed=20261261&act=2&prestep=540&hud=telemetry` |
| 0:33–0:47 | Act III, requested seed | `/?bot=skilled&seed=20261209&act=3&prestep=540&hud=telemetry` |
| 0:47–0:58 | Act III **supplemental seed**: Anomaly Bounty Core harvest | `/?bot=skilled&seed=20261218&act=3&prestep=2900&hud=telemetry` |
| 0:58–1:23 | Act IV boss, requested seed | `/?bot=skilled&seed=20261209&act=4&prestep=240&hud=telemetry` |

Each segment has a 3.5 s caption with act, seed and theme. It was captured with a CDP screencast at about 60 fps and re-encoded with two-pass x264.

## Visual / gameplay audit

- **Title** (`01-title.png`, `02-codex.png`): the monolith art, chassis list (VECTRA-01 / AETHER-VORTEX / GLASS-EDGE) and run-mode toggle render cleanly. The Codex shows all 8 evolution records and closes with `KeyC`.
- **Act II (requested seed 20261209)**: elastic lattice warping and player dash afterimages are visible. **The Refraction Gate is never detonated with this seed**: the gate opens (`GATE · CROSS TO SHATTER`), but the skilled bot has no gate-seeking logic. A deterministic WASM replay showed 0 gate shatters in 240 s. Supplemental seed 20261261 shows `REFRACTION GATE SHATTERED` 8.2 s in (tick 8290), with the gold blast ring and lattice bulge (`03-act2-gate.png`).
- **Act III (requested seed 20261209)**: high-density combat with up to 243 enemies and about 1,450 GPU instances, crimson dashed BeamLancer telegraphs, chain fracture arcs and ×100+ chain detonations (`04-act3-combat.png`). **The Anomaly Bounty Core is not reached in this window**: it spawns about 52 s into the act and expires unharvested. Supplemental seed 20261218 (prestep 2900) shows the core with its radial burst, `BOUNTY · Ns` and then `ANOMALY CORE HARVESTED` (tick 18036).
- **Act IV (requested seed 20261209)**: the `MONOLITH PRISM` boss bar and 6-segment gold fracture shield are present from the start (`05-act4-boss.png`). **The shield breaks 12.5 s in (tick 24447)**, followed by about 12 s of boss combat. The bot stayed at 4/4 HP throughout Act IV (it took 1 hit in Acts II and III and recovered).
- Readability: crimson stays reserved for threats and telegraphs; no off-palette threat colours were seen. No visual corruption, flicker or context loss was seen in any frame reviewed.
- Observation (not a failure): `latticeMaxStrain` peaks at exactly 75.00 in Act III/IV, which looks like a clamp ceiling.
- Recommendation: if the reel should show gate and bounty events on the canonical seed, the bot needs gate/bounty steering, or the M2 handoff should list the alternate seeds above.

## Files

`reel-m2-720p.mp4` · `screenshots/01-title.png` … `05-act4-boss.png` (1280×720) · `logs/telemetry.json` (GL info, per-scene 2 s samples, HUD/DOM event trail, error counts) · `logs/console.log` (harness log; the page emitted no console output).
