# 2026-12-09 M2.5 可读性与前 20 秒体验精修验收记录

- **里程碑**：M2.5（`0.3.1`，对应规格 [M2.5-readability-and-first-minute.md](../tasks/M2.5-readability-and-first-minute.md)）
- **驱动来源**：整合 Devin NVIDIA Tesla T4 GPU 实机录屏复核（`artifacts/m2` @ `f0b1306`，真机锁定 `60.0 FPS` / `0.25–0.32ms` WASM / `0` 报错，但暴露 Boss 上浮撞顶栏与 Bot 不追光门）+ 人类首分钟试玩反馈（前 20 秒缺顿悟连锁与视频中难以 0.2 秒锁定主角）。

## 1. 门禁与平衡实测

| 检查项 | 命令 | 实测结果 |
| --- | --- | --- |
| Rust 单测与不变量 | `cargo test --workspace` | **21/21 PASS**（`0.12s`），新增 Boss 顶栏禁区、开局校准簇早连锁、Skilled Bot 主动穿门等 5 项测试 |
| TypeScript + Vite 构建 | `npm run build` | `0` 错误，`index.html 3.83 KB` / `index.css 3.49 KB` / `index.js 18.00 KB` (gzip) |
| WASM `+simd128` 产物 | `bash scripts/build-wasm.sh` | `176 KB` raw / **`55.1 KB` gzip**（预算 `< 150 KB`） |
| 比特级确定性回放 | `sim-cli replay-check` | `ok: true` (`ticks: 6000`, `digest: 73cbd2e38689d9b2`) |
| 60 局蒙特卡洛平衡门禁 | `sim-cli sweep --runs 20 --profile all --assert-balance` | **PASS**（`7.78s`, `nonFiniteRuns: 0`）：<br>• `Casual`: `10.0%` 胜率、均活 `158.9s`、均 `Lv.9.8`<br>• `Balanced`: `45.0%` 胜率、均活 `241.0s`、均 `Lv.16.6`<br>• `Skilled`: `95.0%` 胜率、均活 `387.7s`、均 `Lv.28.05`、均最大连锁 **`1,099.9`** |
| itch.io HTML5 ZIP 打包 | `node scripts/check.mjs release` | **`504 KB`**（预算 `< 1,800 KB`） |

## 2. 4 幕实机验图结论（Headless Chrome，0 Console / WebGL 报错）

- **Act I (`00:09 · 111.7 FPS`)**：4 层电青截击机、常驻 `PLAYER_GRAZE_R` 战术环、虚线瞄准向量、清晰友方电青弹道与外圈 Snap 环一目了然。
- **Act II (`02:09 · 123.7 FPS`)**：范围内有可引爆晶屑时外圈自动切换流金脉动（`1 ARMED`）；`PrismSplitter` 与 `ShardSiphon` 回归饱和洋红/深紫，彻底消除泛白干扰。
- **Act III (`04:08 · 121.4 FPS · 306 ENT`)**：306 实体与三道绯红预瞄下仍可 0.1 秒锁定主角（冷却中贴身双圈收缩充能环清晰可辨）。
- **Act IV Boss (`06:34 · 107.5 FPS`)**：`MONOLITH PRISM` 多层反向旋转黑晶金纹巨碑完全位于顶栏下方（`y >= 210.0` 无遮挡），右上清晰呈现 Phase-Snap 金色斩击光刃与连锁爆环。
