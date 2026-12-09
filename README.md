# LATTICEBREAK // 晶格裂变

Rust + WebAssembly（SIMD128）+ WebGL2 驱动的高密度暗黑棱镜弹幕生存游戏。

击杀敌人会在实时物理形变的 `64×36` 弹性晶格上留下不稳定晶屑（Volatile Shards）：靠近牵引可稳定升级并累积倍率，或主动触发 **Phase-Snap** 闪现穿刺晶群，引发 2-Tick 错峰连锁裂变、消除敌弹、撕裂晶格并奏响 D 小调五声音阶琶音。

## 快速开始

```bash
# 1. 运行本地快速门禁（单测 + TypeScript 静态检查）
node scripts/check.mjs quick

# 2. 完整门禁（单测 + WASM SIMD128 构建 + 无头回放/压测 + 前端构建）
node scripts/check.mjs full

# 3. 本地开发试玩
cd web && npm install && npm run dev
```

试玩与自动化验证入口：
- 手动试玩：`http://localhost:5173/`
- Act III 自动试玩 Bot：`http://localhost:5173/?bot=skilled&act=3&seed=20261209&hud=telemetry`
- 无遥测纯净画面：`http://localhost:5173/?bot=skilled&act=3&hud=clean`

## 文档入口

- [STATUS.md](STATUS.md) — 当前版本、已验证基线与未闭合边界
- [ROADMAP.md](ROADMAP.md) — 待推进工作包（P0 / P1 / 候选演进）
- [CHANGELOG.md](CHANGELOG.md) — 已完成里程碑历史
- [AGENTS.md](AGENTS.md) — 仓库工作契约、架构红线与多 Agent 分工边界
- [docs/README.md](docs/README.md) — 完整文档导航（架构、开发说明、协作工作流、ADR、美术简报、任务书与日期化记录）
