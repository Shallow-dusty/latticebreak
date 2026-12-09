# Milestone Spec · M1：完整 8 分钟可玩 Demo（WP-01 收尾 + WP-02 + WP-03 + WP-04 + WP-05）

- **目标**：在一个连续闭环中交付可直接浏览器试玩、可直接上传 itch.io、且通过无头平衡门禁的 **LATTICEBREAK 完整 8 分钟可玩 Demo**。
- **工作目录**：`/Users/shallow/04.AI-Prism/25.Latticebreak-worktrees/wp-01`（分支 `feat/wp-01-enemies-bosses`，已含 `WP-01` 暂存改动）
- **运行模式**：**GPT 自主开发 + 自主对抗自审闭环**——中间不回传暂停，全部 5 步完成且通过文末《自主对抗自审清单》与 `node scripts/check.mjs release` 全绿后一次性回交主控。

---

## Step 0 · `WP-01` 2 处小边界收尾（5 分钟）

1. `crates/sim-core/src/world.rs` `kill_enemy()`：将 `FinalBossMonolith` 胜利判定收窄为
   `if kind == EnemyKind::FinalBossMonolith && matches!(self.phase, GamePhase::Playing | GamePhase::LevelUp)`
   避免同帧玩家撞死 `GameOver` 后被“诈尸判胜”，也避免 `Endless` 模式误跳回 `Victory`。
2. `crates/sim-core/src/world.rs` `step_siphon()`：`self.hud.armed_shard_count` 递减改用 `.saturating_sub(...)` 防 debug 下溢。
3. 在 `crates/sim-core/src/lib.rs` 补一条断言：玩家与 FinalBoss 同帧双亡时终态必须保持 `GamePhase::GameOver`。

---

## Step 1 · `WP-02`：3 底盘 × 5 武器 × 15 模块 × 8 共鸣进化

详细规格见 [WP-02-weapons-modules-evolutions.md](WP-02-weapons-modules-evolutions.md)，摘要落地要点：
- **3 底盘**：`Vectra01 (0)` 均衡 4 HP；`AetherVortex (1)` 4 HP + 移动引力拖尾聚晶；`GlassEdge (2)` 2 HP + `+35%` 连锁/擦弹半径 + `2×` Overclock 倍率增速。
- **5 武器（`1..=5`, Rank 1–5 均生效）**：`Prism Lance`（高穿多发）、`Orbit Saw`（公转切晶环）、`Arc Whip`（自动跳电链）、`Pulse Mortar`（重型震格迫击弹）、`Flak Scatter`（近距击退霰弹）。
- **15 模块（`101..=115`）**：全部 15 项必须有真实可测量的力学/战斗效果，严禁空壳 ID。
- **8 共鸣进化（`201..=208`）**：`Kaleidoscope Ray`、`Event Horizon`、`Tesla Lattice`、`Singularity Collapse`、`Ricochet Storm`、`Bullet Time Ripple`、`Supercritical Halo`、`Aegis Nova` 全部接线生效。
- **必补单测**：`all_five_weapons_deal_damage`、`all_eight_evolutions_unlock_and_activate`、`determinism_holds_with_full_build_matrix`。

---

## Step 2 · `WP-03`：Skilled Bot 升级与蒙特卡洛平衡门禁

1. 升级 `crates/sim-core/src/bot.rs`：
   - `Balanced` / `Skilled` Bot 会主动躲避 `BeamLancer` / `Monolith P3` 预警射线、优先击杀/抢爆 `ShardSiphon` 周边晶堆、在聚集高密度晶簇时主动 `Phase-Snap` 触发大连锁（`Skilled` 追求 30–100+ 连锁），并正确升级武器/模块/共鸣进化。
   - `Casual` Bot 保持被动少 Snap 策略，用于验证“不玩核心连锁机制很难过终局 Boss”。
2. 升级 `crates/sim-cli/src/main.rs`：
   - 支持 `sweep --runs N --profile casual|balanced|skilled|all [--assert-balance]`。
   - 当传入 `--assert-balance`（建议 `--runs 20 --profile all`）时，自动校对平衡走廊（若未达标则实调 `world.rs` / `director.rs` / `builds.rs` 数值直至实测通过）：
     - `Casual`：平均存活 `>= 150s`，胜率 `<= 30%`；
     - `Balanced`：胜率 `35%–70%`，平均到达 `Lv.14+`；
     - `Skilled`：胜率 `>= 75%`，平均最大连锁 `>= 30`，`0` panic、`0` NaN。
   - 保持单次 `sweep --runs 20 --profile all` 在发布构建下耗时 `< 10 秒`。

---

## Step 3 · `WP-04`：完整可玩前端 UI（标题页 / 底盘选择 / 每日种子 / 内置共鸣图鉴 / 无尽续战）

1. **标题启动界面（Title Overlay）**：
   - 未带 `?bot=` URL 参数访问时，在实时缓慢呼吸/微动效的弹性晶格背景上叠加极简暗黑棱镜标题层：
     - 标题 `LATTICEBREAK // 晶格裂变` + 一句话核心提示（`ABSORB FOR XP · PHASE-SNAP TO DETONATE`）；
     - **3 底盘选择器**（`VECTRA-01` / `AETHER-VORTEX` / `GLASS-EDGE`），记录解锁/体验状态于 `localStorage`（Demo 期允许直接点选全部 3 底盘试玩，清晰标注推荐度与特性）；
     - 模式切换：**8:00 Arcade Run** vs **Daily Seed（`YYYYMMDD` 确定性种子，展示当日种子号）**；
     - **内置共鸣图鉴按钮（Resonance Codex）**：点击弹出清晰矩阵，列出全部 8 组共鸣配方（武器/模块 A + B → 进化名与效果），局内按 `C` 键或升级界面的图鉴入口也可随时查阅；
     - 可选背景图槽位 `web/public/art/title-bg.webp`（加载失败时零报错优雅回退纯 CSS/WebGL2 背景）；
     - 点击 `LAUNCH [ENTER / SPACE]` 同步解锁 Web Audio 并立刻开局；带 `?bot=` 参数时自动跳过标题直入实机演示（不破坏自动化验证 URL！）。
2. **局内爽感与结算闭环**：
   - 触发 `>= 15` 连锁时，在屏幕上方居中弹出克制的流金连击横幅（如 `×48 CHAIN DETONATION`），不遮挡中心玩家与威胁通道；
   - `GamePhase::Victory` 结算页提供 **`ENTER ENDLESS OVERCLOCK`** 按钮（通知 WASM 切入 `GamePhase::Endless`，需在 `sim-wasm` 新增薄导出 `sim_enter_endless()`，不改动已有 `#[repr(C)]` 结构体布局！）以及 **`INSTANT RESTART [R]`**。

---

## Step 4 · `WP-05`：WebGL2 表现力精修与 16:9 精准坐标映射

1. **Snap 连通金丝预览**：当 `snap_cooldown == 0` 时，在 `render_pack.rs`（或单独轻量线缓冲）为进入 `snap_radius` 的流金晶屑绘制极细微弱金丝/高亮脉冲（控制数量上限 `<= 96` 条，避免视觉噪点），让玩家冲刺前一眼感知连锁范围。
2. **SDF 造型与 Bloom 精修**（`web/src/renderer/shaders.ts`）：
   - 锐化 `ShapeId::Chevron`（燕尾缺口更清晰，不退化成斜菱形）；
   - 适度收敛 `ShardSiphon`（`#C084FC`）的 HDR `glow_param`（如 `1.35 -> 0.95`），保留高贵暗紫辨识度而非在 ACES 下过曝发白；
   - 为 `FinalBossMonolith` 渲染随 `aux_param`（`shield_frac`）实时缺口收缩的金色折射护盾外环。
3. **全宽高比 16:9 视口保真与精准瞄准**（`gl2Renderer.ts` + `input.ts`）：
   - 在超宽屏或竖屏窗口下保持 `16:9` 居中 letterbox/pillarbox 渲染，不拉伸变形，同时让 `input.ts` 的鼠标坐标精确反投影到 `1920×1080` 逻辑竞技场坐标。

---

## Step 5 · GPT 自主对抗自审清单（提交回交前必逐项自查至 PASS）

完成编码后，请在本 worktree 内以**严格对抗视角**逐项自查并修复所有问题（可自主迭代多轮，全部 `PASS` 后再回报）：

1. **ABI 与硬不变量**：
   - `crates/sim-core/Cargo.toml` 与 `sim-wasm/Cargo.toml` 仍为 0 外部依赖；`web/package.json` 仍为 0 运行时依赖；
   - `protocol_abi_sizes` 单测通过；`HudSnapshot` / `GpuInstance` / `AudioEvent` / `UpgradeChoice` 字段与 `wasmBridge.ts` 偏移 100% 一致；
   - 检索全仓库确认**零 `SharedArrayBuffer`**、**零 `std::time` / `SystemTime` / 非确定性哈希（如 `HashMap` 迭代顺序影响逻辑）**；
   - 确认 `#FF2E5B` / `COL_THREAT_CRIMSON` 未被任何我方武器、晶屑或粒子使用；Layer 3 仍为最后打包层；
   - 确认 `World::step()` 内无动态 `Vec` 扩容或无限循环。
2. **功能与平衡门禁**：
   - `cargo test --workspace` 全绿（含所有新旧单测）；
   - `cargo run --release -p sim-cli -- replay-check` 比特级一致；
   - `cargo run --release -p sim-cli -- sweep --runs 20 --profile all --assert-balance` 实测通过；
   - `node scripts/check.mjs release` 全绿，且 `dist/latticebreak-itch.zip` `< 500 KB`（`wasm` gzip `< 150 KB`）。
3. **真实浏览器烟雾验证（如本机 Chrome 可调用）**：
   - 启临时本地静态服跑一次无头 Chrome 访问 `/?bot=skilled&act=3&prestep=360&seed=20261209&hud=telemetry&mute=1` 与默认首页 `/`，确认 0 console/WebGL/Shader 报错。
4. **提交卫生**：
   - 勿触碰主仓 `/Users/shallow/04.AI-Prism/25.Latticebreak`；所有改动留在 `wp-01` worktree；
   - 若无法连 1Password SSH Agent，严禁 `--no-verify` 或改 git 配置绕过签名，保持干净 `git add -A` 暂存态（不含 `build/`、`dist/`、`target/`、`web/public/wasm/*.wasm` 等忽略物）。

---

## 回交报告格式（只需一次最终汇报）
完成后汇报：
1. 各步骤（Step 0–4）核心改动与文件清单；
2. 自主对抗自审结果（每轮发现并修复的问题摘要 + 最终 `PASS` 结论）；
3. `node scripts/check.mjs release`、`sim-cli sweep --runs 20 --profile all --assert-balance` 与 WASM / ZIP 体积实测输出。
