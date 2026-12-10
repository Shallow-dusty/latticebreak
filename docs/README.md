# 文档导航

## 先看哪份

| 你要做什么 | 入口 | 内容归属 |
| --- | --- | --- |
| 了解项目定位与快速开始 | [项目 README](../README.md) | 玩法简介、启动命令与自动化试玩入口 |
| 了解当前版本与已验证边界 | [STATUS](../STATUS.md) | 当前版本、已跑通门禁基线与未闭合范围 |
| 查看待办工作包与优先级 | [ROADMAP](../ROADMAP.md) | P0 / P1 工作包及后续候选方向 |
| 改代码、跑门禁、查目录契约 | [开发说明](development.md) | 工具链、目录地图、`scripts/check.mjs` 与 ABI 契约 |
| 多 Agent 协作与派单验收 | [协作工作流](workflow.md) | 主控 / GPT(Sol) / Astra / Devin 分工、熔断与双分支协议 |
| 查历史已完成里程碑 | [CHANGELOG](../CHANGELOG.md) | 版本与里程碑变更历史 |

现行契约以代码、`AGENTS.md` 与主题文档为准；[STATUS](../STATUS.md) 中的日期与验证范围决定当前有效证据。

## 设计、决策与美术

- [核心玩法与引擎架构规格](architecture.md)（含视觉可读性蓝图与 60Hz 数学校验曲线）
- [ADR-0001：纯 Rust WASM + WebGL2 + 零 SharedArrayBuffer 选型](decisions/0001-architecture-and-stack.md)
- [CPA 商店与标题美术简报](art-brief.md)

## 当前可执行任务书：`tasks/`

供开发窗口（GPT / Codex）在独立 `git worktree` 内按里程碑闭环自驱实施：

- [M3：主动晶格引力操控、幕间法则契约、差异化底盘与 ZERO-GUN 无枪模式（已完工）](tasks/M3-gameplay-elevation.md)
- [M2.5：0.2 秒可读性、前 20 秒顿悟体验与 Boss 压迫感（已完工）](tasks/M2.5-readability-and-first-minute.md)
- [M2：商业级卖相、场内动态事件与动态电子脉冲（已完工）](tasks/M2-commercial-polish.md)
- [M1：完整 8 分钟可玩 Demo（已完工）](tasks/M1-playable-demo.md)
- [WP-01：6 类敌人 AI 与双 Boss 状态机（细则参考）](tasks/WP-01-enemies-and-bosses.md)
- [WP-02：3 底盘 × 5 武器 × 15 模块 × 8 共鸣进化（细则参考）](tasks/WP-02-weapons-modules-evolutions.md)

## 日期化证据记录：`records/`

记录当时节点的调研、验收与实测数据；后续轮次追加独立日期文件，不修改历史记录：

- [2026-12-10 M3 玩法升维（主动晶格引力、法则契约与无枪模式）验收记录](records/2026-12-10-m3-gameplay-elevation.md)
- [2026-12-09 M2.5 可读性与前 20 秒体验精修验收记录](records/2026-12-09-m25-readability.md)
- [2026-12-09 M2 商业打磨、场内动态事件与动态电子脉冲验收记录](records/2026-12-09-m2-commercial-polish.md)
- [2026-12-09 M1 完整 8 分钟可玩 Demo 验收记录](records/2026-12-09-m1-playable-demo.md)
- [2026-12-09 市场技术研报、数学校验与骨架首版基线](records/2026-12-09-market-research-and-skeleton.md)

## 历史归档：`90.Archive/`

被替代的设计稿或完工任务书迁入 `docs/90.Archive/` 并附 `ARCHIVE_NOTE.md` 说明来源与替代入口，不作现行实施依据。

## 原始产物不进源码树

本地日志、审计原始报告、基准 JSON、截图与打包压缩包一律留在被忽略的 `build/`、`dist/` 或 `target/`，不提交进代码分支。
