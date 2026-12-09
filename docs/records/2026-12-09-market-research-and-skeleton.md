# 2026-12-09 市场技术调研、数学校验与骨架首版基线记录

## 1. 调研摘要（2026-12-09 · Farsight 核验 60+ 一手来源）

- **市场与竞品**：Valve 于 2026-05-18 正式设立 Steam `Bullet Heaven` 标签；2026 年供给同比增 `+406%`（329 款上线），但 1,000 评论达标率仍达 `13.1%`（全站均值 3.1×），`\$5–\$9.99` 区间最优。突围作品（*BALL x PIT*、*Vital Shell*、*Nova Drift*、*Kill Knight*、*Nodebuster*）共同规律：成熟竞技场容器 + 一句话可说清的核心反转 + 短局紧绷节奏 + 反对 200 小时元货币逼肝 + 内置共鸣图鉴。
- **命名冲突排查**：核实 `Shardwake`（itch.io 已占用）与 `Glasswake`（itch.io & Steam 已占用）；确定 **`LATTICEBREAK`**（及备选 `NULLPRISM` / `SHEARWAVE`）未见冲突。
- **itch.io 与技术选型**：核实 itch.io 开启 `SharedArrayBuffer` 注入的 `COEP: credentialless` 在 Safari 下不可用，因而确立单线程 WASM + SIMD128 + WebGL2 方案（见 [ADR-0001](../decisions/0001-architecture-and-stack.md)）。
- **Devin for Gaming 对齐**：Cognition 于 2026-12 推出独占物理 NVIDIA T4 GPU（VFIO + NvFBC/NVENC WebTransport 60fps）与内置 `Testing & Video Recordings`，故在骨架阶段即预埋 `sim-cli` 压测、URL 自动试玩 Bot 与 `window.__LATTICE_DEBUG__`。

## 2. 首版骨架验收记录（2026-12-09）

| 检查项 | 命令 | 结果 |
| --- | --- | --- |
| Rust 核心不变量测试 | `cargo test --workspace` | 5/5 PASS（ABI 32B/104B/12B/20B、比特级确定性回放、晶格 20× 冲击 0 NaN、空间哈希、800 晶 64/tick 连锁） |
| WASM SIMD128 构建 | `bash scripts/build-wasm.sh` | `120 KB` raw / **`34.6 KB` gzip**（0.57s） |
| 无头确定性回放 | `cargo run --release -p sim-cli -- replay-check` | PASS (`ok: true`) |
| 前端 TypeScript + 打包 | `npm run build` + `bash scripts/pack-itch.sh` | 0 错，`dist/latticebreak-itch.zip` 总重 **`48 KB`**（5 个文件） |
| Headless Chrome WebGL2 实测 | `?bot=skilled&act=3&prestep=320&seed=20261209&hud=telemetry&mute=1` | 0 Shader/WebGL/JS 报错；验证形变晶格、全 9 种 SDF 造型、Dual-Kawase Bloom 与 HUD 正常输出 |

## 3. 当前边界（非本轮完工范围）

本轮仅交付可编译、可测试、可实机渲染的架构骨架与最小垂直切片战斗回路；完整 6 类敌人 AI、双 Boss 多阶段、5 武器 × 15 模块 × 8 共鸣进化、平衡门禁与标题/图鉴 UI 移交 [ROADMAP.md](../../ROADMAP.md) 的 `WP-01`–`WP-06`。
