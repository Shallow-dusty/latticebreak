# Milestone Spec · M3：玩法升维（主动晶格引力操控、幕间法则契约、差异化底盘与 ZERO-GUN 无枪模式）

- **目标**：在 M2.5 极高可读性底座（`0.3.1`、21/21 单测、0.1s 主角锁定、55.1 KB WASM）之上，采用 **“核心物理升维直接融入主玩法 + 无枪模式叠加为标题页可选模式”** 的混合方案，彻底摆脱“老式雷霆战机”观感，打造具备现代独立游戏独特钩子的玩法闭环：
  1. **直接融入主玩法**：右键 / `Shift` **「晶格引力拽（Lattice Pull / Slingshot）」**（让 `64×36` 弹性弹簧网格从背景变成核心物理武器）、Act II/III/IV **幕间 2 选 1「法则改写契约」**、以及 **3 个底盘的差异化操作流派**；
  2. **叠加为可选模式**：标题页新增 **`ZERO-GUN`（无枪纯物理模式）**，与 `8:00 ARCADE` / `DAILY SEED` 并列（完整保留已有 5 武器 / 8 共鸣进化与 60 局平衡门禁，同时提供彻底去枪械化的纯物理空间玩法）。
- **运行模式**：**GPT 在独立 worktree（`../25.Latticebreak-worktrees/m3`，分支 `feat/m3-gameplay-elevation`）内自主开发 + 自主对抗自审闭环（最多 R4）**，全量门禁与 4 场景 Chrome 实机验图全绿后回交主控。
- **架构红线（不可破）**：
  - 0 外部 Rust crate、0 前端运行时依赖、0 `SharedArrayBuffer`、0 墙钟调用；
  - 所有既有 `#[repr(C)]` 结构体字节大小严格冻结（`GpuInstance 32B`、`HudSnapshot 104B`、`AudioEvent 12B`、`UpgradeChoice 20B`），新增状态仅通过增量只读 FFI（如 `sim_set_run_mode`、`sim_contract_bits`）与复用 `UpgradeChoice(kind=3)` 暴露；
  - `#FF2E5B` 严格锁定 Layer 3，`snap_preview_is_bounded_and_preserves_threat_layer`（Layer 1 `TelegraphBeam == 96`）保持全绿。

---

## Step 1 · 主动晶格引力拽（Lattice Pull / Slingshot — `protocol.rs`, `input.ts`, `world.rs`, `render_pack.rs`, `synthAudio.ts`）

让弹性网格不再只是爆炸背景，而是玩家每秒都能亲手操控的空间武器：

1. **输入契约与键位**：
   - 在 `crates/sim-core/src/protocol.rs` 与 `web/src/input.ts` 新增 `pub const INPUT_PULL: u32 = 1 << 3;`；
   - 键位分工清晰化：**`Space`** = `Phase-Snap`（瞬移引爆），**按住鼠标右键 或 `ShiftLeft/ShiftRight`** = `INPUT_PULL`（晶格引力拽；手柄 `LT/B` = Pull，`A/RT` = Snap）；`web/src/input.ts` 在按住右键时持续追踪鼠标世界坐标（即使未点左键也更新 `aimX/aimY`），且 `contextmenu` 保持禁用。
2. **物理模拟与弹弓回弹（`world.rs`）**：
   - 在 `World` 内维护引力能量池 `pull_energy: f32`（`0.0..=1.0`，持续按住可维持约 `2.4s`，松开后 `1.6s` 回满，无硬锁死惩罚）与 `pull_hold_ticks: u32`；
   - 激活 `INPUT_PULL` 且 `pull_energy > 0.05` 时，在玩家朝向鼠标方向的锚点（距玩家截断在 `<= 320 px` 内）建立实时**晶格引力奇点**：
     - 每 tick 向 `WarpingLattice` 施加向内凹陷力（`apply_implosion`，力值与半径受底盘与模式加成），让网格肉眼可见地向准星处绷紧下陷；
     - **聚晶（核心连携）**：将半径 `250 px` 内的 Volatile Shards 高速牵引聚拢至奇点中心，1 秒内即可把零散晶屑捏成密集流金炸弹团；
     - **聚怪与弹幕偏折**：对轻/中型敌人（`SwarmDrifter`、`HexOrbiter`、`PrismSplitter`）施加适度向心牵引，并对半径 `220 px` 内的敌弹施加**切向/曲率偏折加速度**（让弹幕绕着凹陷网格拐弯，提供极爽的空间规避技巧）；
     - **松手回弹（Slingshot Snap-Back）**：按住 `>= 15 ticks` 后松开时，触发一次短促弹性回弹波，将奇点内晶屑向心压紧一瞬间并向晶格注入弹性涟漪 + 触发新音效 `AudioEventKind::LatticePull = 13`（低频弹性扫频，零外部音频文件）。
3. **Layer 2 可视化（`render_pack.rs`）**：
   - 拉拽激活时在 **Layer 2** 绘制一条连接主角与奇点的电青-微紫牵引光束（非虚线 `TelegraphBeam`），以及奇点处 2 道反向慢旋收缩引力环（`ShockRing`, `FLAG_HOLLOW`，严禁使用 `#FF2E5B`），让玩家与录屏观众一眼看懂“主角正在把这片空间和晶屑扯成一团”。

---

## Step 2 · 幕间 2 选 1「法则改写契约」（Act Fracture Contracts — `builds.rs`, `world.rs`, `hud.ts`, `codexData.ts`）

打破“8 分钟规则一成不变”的单调感，每次跨幕（进入 **Act II `120s`**、**Act III `240s`**、**Act IV `360s`**）弹出一次高张力的 **2 选 1 场地法则突变**：

1. **零 ABI 破坏接入方式**：
   - 复用 `GamePhase::LevelUp` 与 `upgrade_choices` 数组：弹出契约时填入 2 张卡（`upgrade_choices[0]`、`upgrade_choices[1]` 的 `kind = 3`、`item_id ∈ 301..=304`，`upgrade_choices[2].item_id = 0`），玩家按 `[1]` / `[2]` 或点击卡片即可签下契约并立即恢复战斗；同一局内已签过的契约不会重复出现。
   - 在 `crates/sim-wasm/src/lib.rs` 与 `web/src/wasmBridge.ts` 增量暴露只读函数 `sim_contract_bits() -> u32`（bits `0..3` 对应 `301..304` 激活态），并在 `web/src/main.ts` 支持 `?contract=time|mirror|well|glass` 便于实机验证与录屏。
2. **4 项改变底层玩法的法则契约**：
   - **`301 · STATIC BULLET-TIME`（静立子弹时间，*SUPERHOT* 法则）**：当玩家主动停止移动（`move_x.abs() + move_y.abs() < 0.1`）时，敌人移动与敌弹飞行速度平滑降至 **32%**（配合微弱电青屏幕/玩家呼吸脉冲反馈），方便在弹幕海里精准规划瞬移斩击；代价：玩家移动时敌人射速 +15%。
   - **`302 · MIRROR BOUNDARIES`（镜面折射墙）**：竞技场四壁化作棱镜反射面——友方弹道撞墙反弹 **2 次**（每次反弹伤害 `+25%`），敌方普通弹道也反弹 **1 次**；激活时在 Layer 1 场缘渲染极淡电青/金镜面边界提示。
   - **`303 · SINGULARITY CORE`（中心引力井）**：竞技场中心 `(960, 540)` 永久形成一座可见的旋转晶格凹陷漩涡，持续拉扯全场晶屑向中央汇聚成超级炸弹巢并微弱弯曲途经弹幕；连锁跳距 **`+22%`**、得分 **`+35%`**。
   - **`304 · GLASS PROTOCOL`（纯爆破协议）**：普通贴近移动不再自动吸收晶屑拿经验（关闭被动吸收），所有经验改为通过 **Phase-Snap 连锁引爆 / 折射光门** 集中收割（且经验倍率提升至 **`1.75×`**、每 `>= 10` 连锁额外返还 `+6` 擦弹护盾充能并翻倍流金晶屑掉落）。
3. **UI 呈现（`hud.ts`, `codexData.ts`, `polish.css`）**：
   - 当 `choices[0].kind === 3` 时，升级弹窗切换为醒目的流金/深紫双卡布局：**`ACT FRACTURE CONTRACT // REWRITE ARENA RULES`**，清晰写出 **EFFECT（机制红利）** 与 **RISK（代价）**；
   - 已签契约以极简徽标（`TIME` / `MIRROR` / `WELL` / `GLASS`）紧贴底部构筑条展示，继续遵守 HUD 总占屏 `<= 8%` 红线。

---

## Step 3 · 3 个底盘真正差异化手感（`builds.rs`, `world.rs`, `index.html`）

让换底盘不再只是换血量，而是换一套截然不同的现代街机流派：

1. **`VECTRA-01`（经典全能瞬移爆破）**：4 HP，均衡射击 + 晶格拽 + 瞬移连锁。
2. **`AETHER-VORTEX`（引力掌控流）**：4 HP，**晶格引力拽半径 `+40%`、牵引力 `+55%`、能量上限 `+50%`**，且被拉进引力奇点高速聚拢的晶屑在飞掠敌人时会造成切割伤害，把拉拽本身变成清怪武器！
3. **`GLASS-EDGE`（*Katana ZERO* 无限闪斩流）**：2 HP 高风险高回报，**每当一次 `Phase-Snap` 触发 `>= 4` 连锁或穿过并引爆一座 Refraction Gate 时，立刻将 `snap_cooldown` 清零重置**！高手可以借晶屑和光门打出连续不落地的全屏瞬移连斩！
4. 同步更新标题页 3 张底盘卡片文案（`web/index.html`），一眼说明各自独特机制。

---

## Step 4 · 叠加可选「`ZERO-GUN` 无枪纯物理模式」（`world.rs`, `arena_events.rs`, `sim-wasm`, `launch.ts`, `main.ts`）

保留完整 `8:00 ARCADE` 与 `DAILY SEED`，并在标题页叠加一个彻底撕掉“雷霆战机”标签的纯物理模式：

1. **模式接入**：
   - 在 `sim-core` 增加 `RunMode`（`Arcade = 0`, `ZeroGun = 1`），`sim-wasm` 新增 `sim_set_run_mode(mode: u32)`（默认 `Arcade`，不破坏旧 `sim_init` 签名）；`web/src/main.ts` 支持 `?mode=zerogun` URL 参数直接启动。
   - 标题页模式切换胶囊升级为 3 项：**`8:00 ARCADE` · `ZERO-GUN` · `DAILY SEED`**，并在底栏快捷提示更新为 `WASD MOVE · RMB/SHIFT PULL LATTICE · SPACE PHASE-SNAP · ESC PAUSE · M MUTE`。
2. **`ZERO-GUN` 专属规则（纯物理空间清屏）**：
   - **彻底禁用全部枪械发射**（`0` 发友方普通子弹！升级抽卡池自动过滤纯枪械武器升级，聚焦模块、连锁强化、共鸣与幕间法则契约）；
   - **高频折射光门**：首座光门提前至 **`0:08`（`480 ticks`）**，后续每 `16–20s` 刷新，场上最多同时存在 **`3` 座**；
   - **自然游离晶簇 + 强化引力拽**：每 `5s` 在安全敌群附近自然凝结一簇 `5–7` 颗游离晶屑供玩家牵引引爆，且 `ZERO-GUN` 下晶格引力拽半径额外 `+35%`、充能更快；
   - **`Skilled` Bot 适配**：在 `bot.rs` 中让 `Skilled` Bot 在普通模式与 `ZeroGun` 模式下都会智能使用 `INPUT_PULL` 聚晶（当附近有零散晶屑且冷却将好时短促拉拽聚拢）并智能签选契约，确保 `ZeroGun` 模式同样具备高度可玩性与可演示性。

---

## Step 5 · 回归测试、平衡门禁与实机验图（全部 PASS 后回交主控）

1. **必补 5 项 Rust 回归单测（`crates/sim-core/src/lib.rs`）**：
   - `lattice_pull_herds_shards_and_bends_bullets`：验证按住 `INPUT_PULL` 会向锚点聚拢晶屑、产生晶格形变并偏折敌弹；
   - `fracture_contracts_trigger_at_act_transitions_and_apply_rules`：验证 Act II/III/IV 跨幕弹出 `kind == 3` 双卡契约，且 4 项法则（静立减速、镜面反弹、中心引力井、纯爆破关闭被动吸取）全部真实生效；
   - `glass_edge_resets_snap_on_chain_and_gate`：验证 `GlassEdge` 底盘在 `>= 4` 连锁或穿门引爆时瞬间重置 `snap_cooldown == 0`；
   - `zero_gun_mode_fires_zero_bullets_and_accelerates_gates`：验证 `ZeroGun` 模式整局 `0` 发友方子弹且 10 秒内刷出光门与游离晶簇；
   - `zero_gun_mode_survivable_with_skilled_bot`：验证 `Skilled` Bot 在 `ZeroGun` 模式下稳定跑完至少 90 秒、打出有效连锁与光门引爆且 `0` NaN。
2. **全量门禁必须 100% 全绿**：
   - 运行 `node scripts/check.mjs release`：全部 `26+` Rust 单测全绿、`tsc --noEmit` 0 错、WASM gzip `< 150 KB`、`replay-check` 比特级一致、**60 局蒙特卡洛平衡走廊（`Casual / Balanced / Skilled` 三档全 PASS、`nonFiniteRuns == 0`）**、itch.io ZIP `< 1,800 KB`。
3. **本机 Headless Chrome 4 场景实机验图（0 Console / WebGL 报错）**：
   - `/` 标题页：确认 3 项模式胶囊（`8:00 ARCADE` / `ZERO-GUN` / `DAILY SEED`）与 3 张差异化底盘卡排版精致无溢出；
   - Act II 实机（带 `?contract=well` 或主动触发 Pull）：确认晶格引力奇点/牵引光束与底部契约徽标清晰美观；
   - `ZERO-GUN` 模式实机（`/?bot=skilled&mode=zerogun&seed=20261209&prestep=900&hud=telemetry`）：确认无枪械、多光门与密集晶屑连锁清晰可读；
   - 跨幕 `ACT FRACTURE CONTRACT` 双卡弹窗（确认 `[1][2]` 双卡视觉层次高级、无溢出）。
4. **交接纪律**：保持主仓 `/Users/shallow/04.AI-Prism/25.Latticebreak` 干净，所有改动留在 `m3` worktree 的 `git add -A` 暂存态，不绕过 1Password SSH 签名，不向源码树提交截图或日志。
