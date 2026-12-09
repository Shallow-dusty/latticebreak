# ADR-0001: 纯 Rust 确定性核心 + 原始 WASM ABI + WebGL2（禁用 SharedArrayBuffer）

- **日期**：2026-12-09
- **状态**：已采纳（Accepted）

## 背景

`25.Latticebreak` 目标是一款在浏览器（itch.io HTML5 嵌入页）与桌面端均能以 **60 FPS 稳定承载 10,000+ 同屏实体与实时形变弹性晶格** 的高密度弹幕生存游戏，同时需要支持**秒级无头蒙特卡洛数值压测**与 **Devin NVIDIA T4 GPU 自动化视觉验收**。

## 决策

1. **仿真层采用纯零依赖 Rust (`sim-core`) + 预分配 SoA 内存（`2.09 MB`）**，放弃 Bevy 0.18 / Godot Web 导出。
2. **WASM 桥接层采用原生 `extern "C"` 零拷贝线性内存 ABI + `target-feature=+simd128`**，不引入 `wasm-bindgen` 重胶水，且**明确禁用 `SharedArrayBuffer` 多线程**。
3. **渲染层采用原生 WebGL2（5-Pass：弹性晶格 + 单 Call 2D SDF + 3 级 Dual-Kawase Bloom + ACES 合成）**，暂不以 WebGPU 为默认主后端。
4. **音频层采用零资产 Web Audio API 程序化合成**（32 声部池 + `DynamicsCompressorNode`）。

## 依据（基于 2026-12 实证调研）

- **规避 itch.io × Safari 致命坑**：itch.io 开启实验性 `SharedArrayBuffer` 后会下发 `COEP: credentialless`，但 Safari 至今不支持该头，直接导致 macOS / iOS Safari 玩家无法启动多线程构建，并破坏跨源资源与原有 `localStorage`。单线程 WASM + SIMD128 已获 Chrome 91+ / Firefox 89+ / Safari 16.4+ 全覆盖，零兼容风险。
- **极致包体与冷启动**：Bevy 0.18 Web 裁剪后仍需 5–15 MB（Brotli ~2.6 MB）且编译慢；纯 Rust 方案实测产出的 `.wasm` 仅 **`120 KB` 裸包 / `34.6 KB` gzip**，整个 itch.io ZIP 仅 **`48 KB`**，网页点击 300 ms 内即开玩。
- **WebGL2 全端覆盖**：2026 年 9 月起 Firefox 在 Linux 与 Android 上的 WebGPU 仍仅限 Nightly；对 2D Instanced SDF 而言，WebGL2 单次 `drawArraysInstanced` + `gl.bufferSubData`（峰值 `418.2 KB/帧`）远未触及性能瓶颈，且在 Devin Linux T4 GPU 与全桌面端 100% 稳定。
- **无头 QA 天然解耦**：纯 Rust `sim-core` 零 DOM 依赖，原生 `sim-cli` 几秒即可跑完几十至上千局完整 8 分钟确定性模拟，直接充当 CI 数值门禁。

## 后果与约束

- `crates/sim-core/src/protocol.rs` 与 `web/src/wasmBridge.ts` 之间的 `#[repr(C)]` 内存偏移需由单测 `protocol_abi_sizes` 严格守卫。
- 局内战斗坚持 100% 程序化 SDF，不引入大体积精灵图集；商店封面与标题大气背景作为可选静态 WebP/PNG 资产隔离在 `web/public/art/`。
