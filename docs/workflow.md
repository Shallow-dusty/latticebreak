# 多 Agent 协作工作流（25.Latticebreak · 自有仓加速版）

自有原创仓不照搬上游 PR 的逐小步来回交互，采用 **“大里程碑闭环自驱 + 阶段性主控收口”** 节奏：

```text
① 主控定里程碑规格 (M1 / M2)
        │
        ▼
② GPT 独立 worktree 自主开发 + 自主对抗自审 (内部闭环迭代 R1..R4，全绿 check.mjs release)
        │
        ▼  (仅在出完整可玩 Demo / 大版本节点回交)
③ 主控总览复核 + 实机抽检 + 1Password SSH 签名合入 main + 推远端 + 刷 STATUS/CHANGELOG
        │
        ▼  (按需)
④ Devin T4 GPU 远端双分支实机验收与录屏 (review/<slug> + --orphan artifacts/<slug>)
```

---

## 1. 角色与节奏分工

| 角色 | 职责 | 何时介入 |
| --- | --- | --- |
| **主控（Architect）** | 架构边界、大里程碑规格书（`docs/tasks/M*.md`）、里程碑总审、实机抽验、SSH 签名合入 `main`、刷新 `STATUS.md` / `ROADMAP.md` / `CHANGELOG.md`。 | 里程碑立项 + 里程碑交付收口（不在每个小 WP 来回打断）。 |
| **GPT / Codex（开发 + 自审闭环）** | 在仓外独立 worktree（`../25.Latticebreak-worktrees/<slug>`）内连续跑完整个里程碑全部子任务，完成后自行按 `M*.md` 的对抗自审清单逐条检查并修到自审 `PASS`，且 `node scripts/check.mjs release` 全绿后再回交。 | 整个里程碑期间自主闭环，无需中途请示。 |
| **Devin（按需 · GPU 实机验收与录屏）** | 仅在完整 Demo / 发版节点启用，走 `scripts/devin-handoff.sh` 双分支协议（`review/<slug>` + `--orphan artifacts/<slug>`）在 NVIDIA T4 GPU 上做 60fps 实机验收与 `@devinai` 演示录屏。 | 里程碑合流后按需触发。 |

---

## 2. 质量与签推红线（不可放宽）

1. **门禁不妥协**：里程碑回交前必须在 worktree 内跑通 `node scripts/check.mjs release`（Rust 全量单测 + TS 严格检查 + WASM SIMD128 构建 + `sim-cli` 确定性回放与平衡压测 + Vite 构建 + itch.io ZIP 打包）。
2. **签名纪律**：开发窗口若连不上 1Password SSH Agent，严禁 `--no-verify` 或篡改 git config 绕过签名，保持全绿 `git add` 暂存态（或按需未签名本地提交，交主控在 `main` 上统一 `commit -S` 压成干净签名提交）。
3. **熔断**：GPT 内部同一卡点连续自审 4 轮（`R4`）仍无法收敛时，停止硬改并带清晰复现与候选方案回交主控/用户拍板。
4. **双通道不混写**：外部主控（Antigravity）只产出单条可直接贴进独立开发窗口的完整指令；Pi 主控走原生通道。
