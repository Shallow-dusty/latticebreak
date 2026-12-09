# 2026-12-09 M2 商业打磨、场内动态事件与动态电子脉冲验收记录

- **里程碑**：M2（`0.3.0`，对应规格 [M2-commercial-polish.md](../tasks/M2-commercial-polish.md)）
- **审核方式**：GPT 独立 worktree 自主开发自审闭环 + 主控全量静态不变量审查、`node scripts/check.mjs release` 全门禁复测、60 局蒙特卡洛平衡压测与 4 幕 Headless Chrome WebGL2 实机验图

## 1. 门禁与平衡实测

| 检查项 | 命令 | 实测结果 |
| --- | --- | --- |
| Rust 单测与不变量 | `cargo test --workspace` | **16/16 PASS**（`0.12s`），含 `refraction_gate_spawns_and_detonates_on_pass` 与 `anomaly_bounty_core_grants_reward_on_kill` |
| TypeScript + Vite 构建 | `npm run build` | `0` 错误，`index.html 3.84 KB` / `index.css 3.33 KB` / `index.js 16.98 KB` (gzip) |
| WASM `+simd128` 产物 | `bash scripts/build-wasm.sh` | `172 KB` raw / **`53.3 KB` gzip**（预算 `< 150 KB`） |
| 比特级确定性回放 | `sim-cli replay-check` | `ok: true` (`ticks: 6000`, `digest: dfde48bba551df44`) |
| 60 局蒙特卡洛平衡门禁 | `sim-cli sweep --runs 20 --profile all --assert-balance` | **PASS**（`8.89s`, `nonFiniteRuns: 0`）：<br>• `Casual`: `25.0%` 胜率、均活 `182.1s`、均 `Lv.11.6`<br>• `Balanced`: `65.0%` 胜率、均活 `311.7s`、均 `Lv.22.15`<br>• `Skilled`: `95.0%` 胜率、均活 `405.9s`、均 `Lv.29.2`、均最大连锁 **`1,207.9`** |
| itch.io HTML5 ZIP 打包 | `node scripts/check.mjs release` | **`501 KB`**（含 4 张运行时 CPA 美术 `424 KB`，预算 `< 1,800 KB`） |

## 2. 静态与实机验图结论

- **静态不变量全绿**：0 外部 Rust crate、0 前端运行时依赖、0 `SharedArrayBuffer`、0 墙钟调用、所有旧 `#[repr(C)]` 结构体尺寸与对齐不变、`#FF2E5B` 严格锁在 Layer 3、标题页 0 个原生 `type="radio"` 表单控件。
- **Headless Chrome 4 场景实拍（0 Console / WebGL / Shader / 404 报错）**：
  - `/` 标题页：非对称 Dark Prism 编辑排版、右侧 CPA 裂变黑曜石主视觉 `title-bg.jpg`、左侧 3 枚发光底盘徽章 `chassis-{0,1,2}.jpg` 与胶囊模式切换清晰无破图；
  - `/?bot=skilled&act=2&prestep=540`：`107.7 FPS / 0.00ms WASM`，场中 Refraction Gate 双塔光桥与右上提示、玩家残影丝带与底部构筑条清晰可读；
  - `/?bot=skilled&act=3&prestep=540`：`118.6 FPS / 456 ENT / 0.00ms WASM`，第三幕深靛紫大气色阶、双 `BeamLancer` 猩红预警虚线与高密晶格形变稳定流畅；
  - `/?bot=skilled&act=4&prestep=240`：`107.2 FPS / 0.00ms WASM`，`MONOLITH PRISM` 6 段流金护盾环、双层 Boss 条与第四幕极克制场缘暗红呼吸暗角无遮挡。

## 3. 转入 M3 的收尾动作

本版代码已达发布级门禁，后续进入 M3 实机录屏与分发阶段：通过 `scripts/devin-handoff.sh` 推送 `review/m2` 交 Devin 在远端浏览器/T4 GPU 实机验证并录制 1280×720 演示视频至 `--orphan artifacts/m2`，随后按用户确认公开仓库、上架 itch.io 并提交 `devin.ai/gaming-credits`。
