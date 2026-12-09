# 多 Agent 协作工作流（25.Latticebreak）

本工作流沿用本机 `~/03.AI-Zenith/10.OpenSource/WORKFLOW.md` 的核心分工、熔断、只读审计与 Devin 双分支隔离纪律，并针对原创游戏仓（无上游 PR，但有独立 worktree、Astra 预审与 Devin T4 GPU 实机验收）做了轻量适配。

---

## 1. 任务生命周期状态机

```text
主干： ① 立项定稿 ──▶ ② 开发中 ──▶ ③ 验收中 ──▶ ④ 待签推/合流 ──▶ ⑤ 已合入 main
        [主控]      [GPT / Sol]   [主控+Astra]    [主控验签/你确认]   [主控更新台账]
                        ▲          │ (+Devin GPU)
                        │          ▼ (BLOCK)
返工：                  └─── ↩ 打回定方案 [自审打回 · R1..R4]
                               [主控]
                                 │
                                 ▼ (本地 R4 / 外部 CI R2 → 红灯熔断)
侧袋：                     ⏸ 等你拍板 [你]
```

### 熔断阈值
- **本地自审打回（`[自审打回]`）**：同一接缝允许自驱迭代 `R1`–`R3`；连续 **4 轮（`R4`）** 仍未通过立即熔断进入 `⏸ 等你拍板`。
- **外部 / CI 打回（`[CI打回]`）**：连续 **2 轮（`R2`）** 立即熔断进入 `⏸ 等你拍板`。
- **推前/合流最后铁律**：合入 `main` 或发布前，最后一轮独立审计必须明确返回 **`PASS`**。

---

## 2. 角色分工与执行通道严禁混写

| 角色 / 岗位 | 职责边界 | 禁止事项 |
| --- | --- | --- |
| **主控（Architect）** | 维护架构契约、编写 `docs/tasks/WP-*.md` 任务书、核查 diff 与不变量、主窗口 1Password SSH 签名合流、更新 `STATUS.md` / `ROADMAP.md` / `CHANGELOG.md`。 | 禁止在总控对话里并发跑重型多轮编译或长时间压测。 |
| **开发（GPT / Sol / Codex）** | 在仓外独立 worktree（`../25.Latticebreak-worktrees/<wp>`）按任务书编码、补回归单测、跑完分层门禁。 | 禁止跳过 `③ 验收中` 直接合流；连不上 1Password SSH Agent 时禁止 `--no-verify` 或绕过签名。 |
| **独立审计（Astra，如 `gpt-6.2-astra`）** | 仅在 `git archive` 导出的只读物理副本上复现、跑对抗探针并给出 `PASS / BLOCK` 结论，报告写往 `build/audit/<wp>-rN.md`（被忽略目录）。 | 绝不修改 worktree、不提交、不推送；派发审计指令直给固定 SHA 与边界，**禁写角色扮演抬头**。 |
| **Devin（按需 · GPU 实机/视觉验收）** | 仅用于疑难双审、WebGL2 / T4 GPU 60fps 实机截图录屏、或 `devin.ai/gaming-credits` 演示录像。 | 不承担常规功能开发；严禁将截图/日志提交进代码分支。 |

### 双通道分界
- **通道 A（外部主控，如 Antigravity）**：只输出可直接粘贴给独立开发窗口或独立审计窗口的单条完整指令，不提及 `pi_messenger`。
- **通道 B（Pi 原生主控）**：直接通过 `pi_messenger` 派发给本地工作者，不输出“请手贴窗口”的指令。
- 两条通道严禁在同一份交接表述中混写。

---

## 3. 分层门禁纪律

| 轮次类型 | 适用场景 | 必跑命令 | 目标耗时 |
| --- | --- | --- | --- |
| **轻量轮（`quick`）** | 单模块修补、R1 小修、着色器/UI 调整 | `node scripts/check.mjs quick` | `<= 15s` |
| **重量轮（`full`）** | WP 首次交付、跨层 ABI 变更、平衡调整 | `node scripts/check.mjs full` | `<= 60s` |
| **发版/交接轮（`release`）** | 里程碑定稿、itch.io ZIP 打包、Devin 送审前 | `node scripts/check.mjs release` | `<= 90s` |

---

## 4. Devin 远端双分支协议（与 `10.OpenSource` 完全一致）

当项目创建 `Shallow-dusty/latticebreak` 远端后，统一通过 [scripts/devin-handoff.sh](../scripts/devin-handoff.sh) 与 Devin 交换代码和验收产物：
1. 主控推送纯代码快照：`./scripts/devin-handoff.sh push <worktree> <slug>` → 推至 `origin/review/<slug>`。
2. Devin 在 T4 GPU 环境拉取 `review/<slug>` 执行验收，并用 **`git checkout --orphan artifacts/<slug>`** 回传纯产物分支（`SUMMARY.md`、`logs/`、`screenshots/`、`recordings/`）。
3. 主控回收产物到被忽略目录 `build/devin/<slug>`：`./scripts/devin-handoff.sh pull-artifacts <worktree> <slug> build/devin/<slug>`。
4. 验收归档完毕后清理远端临时分支：`./scripts/devin-handoff.sh cleanup <worktree> <slug>`。

---

## 5. 1Password SSH 签名纪律

- 本机默认启用 1Password SSH 签名提交；同链串行提交，严禁并发多个 `git commit` 撞锁（`failed to fill whole buffer`）。
- 签名超时时直接重试提交并提示轻触 Touch ID，不把 `git commit` 命令行甩给用户手敲。
- 创建远端仓库、首次 `git push` 或公开上传 itch.io 必须先获用户明确确认。
