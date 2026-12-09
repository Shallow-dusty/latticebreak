# 2026-12-09 M1 完整 8 分钟可玩 Demo 验收记录

- **里程碑**：M1（`0.2.0-demo`，整合 `WP-01`–`WP-05`）
- **审核方式**：GPT 自主闭环开发自审 + 主控全量门禁复测、静态不变量审查与 3 场景 Headless Chrome WebGL2 实机验图

## 1. 门禁与平衡实测

| 检查项 | 命令 | 实测结果 |
| --- | --- | --- |
| Rust 单测与不变量 | `cargo test --workspace` | **14/14 PASS**（`0.12s`） |
| TypeScript + Vite 构建 | `npm run build` | `0` 错误，`index.html 3.49 KB` / `index.js 12.82 KB` (gzip) |
| WASM `+simd128` 产物 | `bash scripts/build-wasm.sh` | `160 KB` raw / **`49.9 KB` gzip**（预算 `< 150 KB`） |
| 比特级确定性回放 | `sim-cli replay-check` | `ok: true` (`ticks: 3622`, `digest: ab9f500033b04da8`) |
| 60 局蒙特卡洛平衡门禁 | `sim-cli sweep --runs 20 --profile all --assert-balance` | **PASS**（`7.89s`, `nonFiniteRuns: 0`）：<br>• `Casual`: `25.0%` 胜率、均活 `206.7s`、均 `Lv.12.9`<br>• `Balanced`: `45.0%` 胜率、均活 `225.7s`、均 `Lv.15.2`<br>• `Skilled`: `95.0%` 胜率、均活 `390.8s`、均 `Lv.27.4`、均最大连锁 **`1,130.3`** |
| itch.io ZIP 打包 | `node scripts/check.mjs release` | **`67 KB`**（预算 `< 500 KB`） |

## 2. 静态与实机验图结论

- **零违规**：0 外部 Rust crate、0 前端运行时依赖、0 `SharedArrayBuffer`、0 墙钟调用、`#FF2E5B` 严格锁在 Layer 3（并有 `snap_preview_is_bounded_and_preserves_threat_layer` 守卫）。
- **Headless Chrome 3 场景实拍（0 Console/WebGL/Shader 报错）**：
  - `/` 标题页：3 底盘选择、`Daily Seed · 20261209`、共鸣图鉴入口与 `title-bg.webp` 预留槽位工作正常；
  - `/?bot=skilled&act=3&prestep=420`：新燕尾 `Chevron`、`BeamLancer` 猩红虚线预警、形变晶格与 `133 FPS / 0.00ms WASM` 表现稳定；
  - `/?bot=skilled&act=4&prestep=180`：`MONOLITH PRISM` 6 段流金护盾环与红/金双 Boss 条清晰无遮挡。

## 3. 转入 M2 的已知短板

本版验证了核心玩法与工程底座，但前端 UI 仍偏原生表单风格、缺场内动态事件（裂隙光门 / 异常悬赏）、缺动态电子脉冲配乐与主角拖尾/四幕氛围演进，以及 CPA 商店/标题美术尚未落盘——全部归入 [M2-commercial-polish.md](../tasks/M2-commercial-polish.md)。
