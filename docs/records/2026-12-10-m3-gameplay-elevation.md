# 2026-12-10 M3 玩法升维（主动晶格引力、法则契约与无枪模式）验收记录

- **里程碑**：M3（`0.4.0`，对应规格 [M3-gameplay-elevation.md](../tasks/M3-gameplay-elevation.md)）
- **审核方式**：GPT 独立 worktree 自主闭环开发自审 + 主控全量静态不变量与代码审查、`node scripts/check.mjs release` 复测、60 局蒙特卡洛平衡压测、以及 CDP 无头 Chrome 4 场景实时交互与零报错验图

## 1. 门禁与平衡实测

| 检查项 | 命令 | 实测结果 |
| --- | --- | --- |
| Rust 单测与不变量 | `cargo test --workspace` | **26/26 PASS**（`1.39s`），新增引力拽/契约法则/Glass-Edge 重置/Zero-Gun 零弹与生存 5 项测试 |
| TypeScript + Vite 构建 | `npm run build` | `0` 错误，`index.html 3.92 KB` / `index.css 4.17 KB` / `index.js 19.62 KB` (gzip) |
| WASM `+simd128` 产物 | `bash scripts/build-wasm.sh` | `184 KB` raw / **`59.1 KB` gzip**（预算 `< 150 KB`） |
| 比特级确定性回放 | `sim-cli replay-check` | `ok: true` (`ticks: 6000`, `digest: 79e3eef33bfd85e1`) |
| 60 局蒙特卡洛平衡门禁 | `sim-cli sweep --runs 20 --profile all --assert-balance` | **PASS**（`9.01s`, `nonFiniteRuns: 0`）：<br>• `Casual`: `20.0%` 胜率、均活 `181.3s`、均 `Lv.12.1`<br>• `Balanced`: `55.0%` 胜率、均活 `249.5s`、均 `Lv.17.55`<br>• `Skilled`: `95.0%` 胜率、均活 `379.7s`、均 `Lv.27.80`、均最大连锁 **`979.8`** |
| itch.io HTML5 ZIP 打包 | `node scripts/check.mjs release` | **`510 KB`**（预算 `< 1,800 KB`） |

## 2. 静态与实机验图结论（CDP Headless Chrome，0 Console / Page / WebGL 报错）

- **静态红线全绿**：0 外部 Rust crate、0 前端运行时依赖、0 `SharedArrayBuffer`、0 墙钟调用、`#[repr(C)]` ABI 尺寸冻结、`#FF2E5B` 严格锁在 Layer 3、2 卡契约前后端双端拦截按键 `3` 与空槽点击。
- **4 场景实机验证**：
  - `/` 标题页：3 选 1 模式胶囊（`8:00 ARCADE · ZERO-GUN · DAILY SEED`）、3 张差异化底盘说明与 `RMB/SHIFT PULL LATTICE` 提示完整清晰；
  - Act I 实时右键拉拽（`00:04 · 60.0 FPS · 0.05ms WASM`）：`latticeMaxStrain = 75`、电青牵引光束 + 双旋转引力奇点将网格扯出明显 3D 漏斗，底栏 `PULL` 能量条与流金引导实时联动；
  - Act II 中心引力井契约（`02:06 · 268.0 FPS · ?contract=well`）：竞技场中心永久时空凹陷漏斗与底栏 `◉ WELL` 徽标清晰；
  - `ZERO-GUN` 模式（`00:41 · 60.0 FPS · 0.05ms WASM`）：`activeBullets = 0`、`buildBits = 0`、`maxChain = 34`，底部亮出 `ZERO-GUN` 标识，彻底脱离传统弹幕射击感。
