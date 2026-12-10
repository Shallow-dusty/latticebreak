# latticebreak M3 — live WebGL2 GPU verification

- Code: `review/m3` @ `26097a2e5fea7d3c29ed3bb7027de62f2572fe7d` (verified with `git rev-parse HEAD`, clean tree; no code edits).
- Machine: Ubuntu, NVIDIA Tesla T4 (driver 580.196.07), headed Playwright Chromium on X display `:0`, `--use-gl=angle --use-angle=vulkan`.
- WebGL: `WebGL 2.0 (OpenGL ES 3.0 Chromium)`
- `UNMASKED_RENDERER_WEBGL`: `ANGLE (NVIDIA, Vulkan 1.4.312 (NVIDIA Tesla T4 (0x00001EB8)), NVIDIA)` (hardware GPU, not SwiftShader/llvmpipe). `gl.getError()` = 0 and context not lost after every scene.

## Release gate — `node scripts/check.mjs release` → `ALL RELEASE GATES PASSED`, exit 0

| Gate | Result |
|---|---|
| Rust workspace unit & invariant tests | PASS — 26 passed, 0 failed |
| TypeScript strict typecheck | PASS |
| WASM build (wasm32-unknown-unknown + simd128) | PASS — 184 KB raw / 59.2 KB gzip |
| Headless bit-exact determinism (6000 ticks) | PASS — digest `79e3eef33bfd85e1` |
| Monte Carlo smoke sweep (10 runs, Skilled) | PASS — 9/10 wins |
| Balance corridors (20 seeds × 3 profiles = 60 runs) | PASS — Casual 25%, Balanced 55%, Skilled 95% win |
| Vite production build | PASS |
| itch.io HTML5 ZIP | PASS — 511 KB (< 1800 KB) |

## Error counts (all scenes, whole capture)

| Console errors | Console warnings | Uncaught page errors | WebGL/shader/program errors | Failed requests | HTTP ≥ 400 |
|---|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 | 0 |

## Telemetry per scene (`__LATTICE_DEBUG__.getTelemetry()` every 2 s; first sample at t=0 excluded from percentiles)

| Scene | Samples | FPS p50 / p95 | wasmSimMs p50 / p95 | Peak enemies | Peak bullets (all teams) | Peak shards | Peak GPU instances | Max chain |
|---|---|---|---|---|---|---|---|---|
| Act I core loop (real input) | 8 | 60.0 / 60.0 | 0.276 / 0.337 | 20 | 5 | 15 | 52 | 14 |
| ZERO-GUN (`mode=1`) | 10 | 60.0 / 60.0 | 0.287 / 0.415 | 36 | **0** | 7 | 179 | 34 |
| Act II WELL (`contractBits=4`) | 10 | 60.0 / 60.0 | 0.351 / 0.556 | 149 | 239 | 127 | 711 | 284 |
| Act IV boss → victory | 26 | 60.0 / 60.0 | 0.456 / 0.592 | 313 | 326 | 160 | 1086 | 711 |

FPS is capped by 60 Hz vsync; minimum sampled FPS was 60.0 in every scene. Worst single wasmSimMs sample: 0.977 ms (Act IV).

## Reel — `reel-m3-720p.mp4`

1280×720, H.264 High, yuv420p, 30 fps, 89.2 s, 16.5 MB (two-pass target bitrate). Each scene opens with a 3 s bottom caption.

| # | Scene | In reel | What happens |
|---|---|---|---|
| 1 | Title `/` | 6.1 s | CPA obsidian monolith art; clicks AETHER-VORTEX → GLASS-EDGE → VECTRA-01, then ZERO-GUN → DAILY SEED → 8:00 ARCADE (final state VECTRA-01 + ARCADE pressed). |
| 2 | Act I `/?seed=20261209&hud=telemetry` | 16.0 s | Real Playwright input: click `#launch`; hold left mouse on the calibration cluster 2.8 s; hold right mouse ~2.0 s at an anchor between player and shards; release, then `Space` with `D` held. |
| 3 | ZERO-GUN `/?bot=skilled&mode=zerogun&seed=20261209&prestep=900&hud=telemetry` | 20.0 s | Skilled bot, no player gun. Two chain detonations (×31, ×34) at ~8 s, `GATE · CROSS TO SHATTER` at 9.9 s, `REFRACTION GATE SHATTERED` at 10.8 s. |
| 4 | Act II WELL `/?bot=skilled&seed=20261209&act=2&contract=well&prestep=420&hud=telemetry` | 20.0 s | `◎ WELL` badge in the flight deck the whole scene; central funnel; chains ×43–×76 at ~4 s and ×127 → ×284 at ~16 s. |
| 5 | Act IV `/?bot=skilled&seed=20261209&act=4&prestep=240&hud=telemetry` | 26.5 s (3 cuts) | 0–6 s intro with shield up; 20.6–29.6 s around the 6-segment shield break (25.6 s); 39.6–51.2 s boss kill → `LATTICE SHATTERED // VICTORY` at 46.6 s (score 23,504,318, max chain 711, level 21), held ~4.6 s. |

## Keyframes

- `01-title.png` — title with monolith art, 3 chassis cards, 3 run modes.
- `02-act1-pull.png` — taken 1.15 s into the right-click hold: Pull tether from the ship to the anchor, funnel-shaped lattice dip around the anchor, `pullEnergy` 0.62, 8 shards live.
- `03-zerogun.png` — 14.1 s: `ZERO-GUN` badge, chain craters in the lattice, 0 bullets.
- `04-act2-well.png` — 9.1 s: `◎ WELL` badge, central funnel, 51 shards, 192 bullets, chain craters.
- `05-act4-boss.png` — 4.0 s: MONOLITH PRISM with gold shield, boss bar at `top: 58px` below the timer panel, ×67 chain.

## Observations and limits

- **Act I core loop works with real input.** Right-click sets `INPUT_PULL` (pullEnergy fell 1.0 → 0.62 during the hold), the release fires the pull burst, and the `Space` snap ignited a ×14 chain. The player kept 4/4 HP for the full scene.
- **Act I shard herding is modest.** At the moment of the keyframe most of the 8 shards were still near the pull anchor or drifting toward it rather than packed in a tight clump; the tether and funnel are clearly visible.
- **An earlier Act I take ended in game over** (~11.5 s, player standing still after the snap). The final take adds WASD kiting after the snap and `Tab` to return to auto-aim; it was rerun twice more without HP loss before recording.
- **ZERO-GUN:** `activeBullets` counts both teams and stayed at 0 for the whole scene (sampled every 2 s and in a separate 100 ms probe), so no friendly bullets were fired. Friendly-zero is also asserted by the Rust test `zero_gun_mode_fires_zero_bullets_and_accelerates_gates`.
- **ZERO-GUN Pull use by the skilled bot is brief.** In a 100 ms probe of the same URL, pullEnergy dropped below 1.0 in only 5 of 192 samples (min 0.86, around the gate shatter at ~10.3 s). The 2 s telemetry samples missed it, and `03-zerogun.png` does not show an active Pull tether.
- **WELL:** the badge and central funnel are clearly visible. The skilled bot also used Pull here (21 of 193 probe samples, min 0.82). Bullet curvature near the well was not measured or separately confirmed.
- **Act IV:** the boss bar sits at 58 px, below the top timer panel. The boss body is below the HUD in the keyframe and the checked reel frames. The shield broke at 25.6 s, versus 12.5 s on M2.
- No HUD overlap or clipping in the five keyframes.
