# Milestone Spec · M2：商业级卖相、场内动态事件与动态电子脉冲（从技术 Demo 到精品独游）

- **目标**：在 M1 扎实底座（14/14 单测、60 局平衡门禁、`49.9 KB` WASM）之上，一次性补齐让玩家与 Devin 审核员“**前 5 秒就觉得像 Steam 发售级精品独游**”的 4 大维度：
  1. **商业级 UI 重塑 + CPA 视觉资产接线**（彻底消灭原生 HTML radio 表单感）；
  2. **战斗视觉纵深、四幕氛围演进与连锁爆裂爽感**；
  3. **场内动态交互机制**（致敬 *Geometry Wars 2* 的**裂隙光门 Refraction Gates** + **限时异常悬赏 Anomaly Bounty**）；
  4. **动态程序化暗黑电音脉冲 BGM + 立体声声像 + 暂停/音量控制**。
- **运行模式**：**GPT 在独立 worktree 内自主开发 + 自主对抗自审闭环**，全部通过文末自审清单与 `node scripts/check.mjs release` 后一次性回交主控。

---

## Step 1 · 场内动态事件（`crates/sim-core` — 打破空场单调）

保持零外部 crate、零运行时堆分配与 `#[repr(C)]` ABI 字节兼容（**严禁破坏 `GpuInstance(32B)`、`HudSnapshot(104B)`、`AudioEvent(12B)`、`UpgradeChoice(20B)` 大小**；可安全复用 `ShapeId` 与现有预分配缓冲，或在 `HudSnapshot` 确实需要新字段时同步更新 `protocol.rs`、`protocol_abi_sizes` 与 `wasmBridge.ts` 并在自审中重点核验）：

### 1.1 裂隙光门（Refraction Gate — 致敬 Geometry Wars 2 Pacifism）
- **生成节奏**：自 `0:30` 起，每 `38–44 秒` 在竞技场安全内区（距边界 `>= 220 px`、距玩家 `>= 240 px`）刷出 1 座裂隙光门（同时最多 `2` 座，寿命 `22 秒`，最后 `4 秒` 闪烁预警）。
- **物理与视觉**：光门由 2 根间距 `130 px` 的流金/电青棱镜塔柱与中间高能光幕组成（用 `ShapeId::Diamond` 塔柱 + `ShapeId::TelegraphBeam` 非虚线高能光带渲染，Layer 1/2，**严禁使用 `#FF2E5B`**）。
- **触发机制**：玩家移动或 `Phase-Snap` 穿过两柱连线线段（距线段 `< 24 px`）时瞬间引爆光门：
  - 以光门中心爆出半径 `280 px` 的定向裂变冲击波，瞬间重创范围内敌群、**清除范围内全部敌弹**、向 `WarpingLattice` 注入巨型爆炸波（`force = 68.0, radius = 320.0`）；
  - 在爆点撒下 `14` 枚高密流金晶屑（立刻成为绝佳二次连锁燃料！）并叠加 `+2.0×` Overclock 倍率 + `33 ms` 顿帧 + `AudioEventKind::BossBreak` 级别听觉爆点。

### 1.2 限时异常悬赏（Anomaly Bounty Core）
- **触发节点**：Act II（`2:45`）与 Act III（`5:00`）各触发 1 次（单局共 2 次），在竞技场偏离玩家处刷出 1 枚金色旋转过载晶核（高血量但对连锁伤 `2.5×` 易伤），自带 `22 秒` 收缩外环倒计时（通过 `ShapeId::ShockRing` 的 `aux_param` 或半径直观展示）。
- **回报**：在倒计时结束前击破，立刻爆出 `24` 枚晶屑 + 直接奖励 `1` 次完整升级/共鸣进化机会 + 大幅得分加成；超时则静默坍缩消失，不惩罚玩家。

---

## Step 2 · 战斗视觉纵深、拖尾残影与四幕动态色温（`render_pack.rs`, `shaders.ts`, `gl2Renderer.ts`）

1. **主角高速拖尾残影（Afterimage Ribbon）**：
   - 在 `World` 内维护固定容量 `10` 帧环形历史位置数组；每帧在 Layer 1 打包渐变衰减的电青/骨白棱镜残影（Phase-Snap 闪现瞬间额外生成 `6` 枚沿瞬移路径等距排列的高亮残影），让走位与闪现肉眼可见的“丝滑带风”。
2. **连锁裂变金色折线网（Chain Fracture Arcs）**：
   - 每次 `ChainEngine` 传播下一跳（`parent -> child`）时，记录至多 `48` 条短寿（`0.16s`）流金裂纹光弧，用非虚线 `ShapeId::TelegraphBeam` 渲染——触发 500 晶连锁时整片战场会瞬间绽放出玻璃碎裂般的金色闪电网络！
3. **四幕氛围色温演进 & 远景深层空间（Pass 0 / Composite Shader）**：
   - 向 `LATTICE_FRAG` 与 `COMPOSITE_FRAG` 传入统一 uniform `uAct`（`1.0..5.0`）与 `uTime`：
     - **Act I（Calibration）**：冷冽黑曜石蓝 `#07080F` + 冰青晶格应变光；
     - **Act II（Refraction）**：晶格高应变区融入微暖琥珀/香槟金高光；
     - **Act III（Critical Mass）**：深靛紫暗角氛围 + 更敏锐的晶格应变折射；
     - **Act IV（Lattice Collapse）**：场缘极克制的暗红呼吸暗角（绝不侵入中央主战场，保持 Tier 3 猩红弹幕 `>= 7:1` 对比度！）；
   - 在 Pass 0 或底层叠加极淡缓慢旋转的建筑感几何星环 / 视差微尘（`alpha <= 0.12`），彻底告别“黑纸贴网格”的平面感。
4. **连击与事件飘字横幅**：
   - 触发光门引爆（`REFRACTION GATE SHATTERED`）、异常悬赏击破（`ANOMALY CORE HARVESTED`）、以及 `>= 25` 连锁时，在 HUD 上方提供干脆克制的流金动效横幅（不遮挡角色与弹幕）。

---

## Step 3 · 商业级 UI 视觉重塑 & CPA 美术接入（`web/index.html`, `web/src/ui/`）

仓库 `web/public/art/` 中已落盘经过视觉验收的 CPA 资产（`title-bg.jpg`、`chassis-0.jpg`、`chassis-1.jpg`、`chassis-2.jpg`，商店/社交图存放于 `docs/storefront/itch-cover.png`、`docs/storefront/social-og.png`）：

1. **彻底去除标题页原生表单感**：
   - 移除所有裸 `<input type="radio">` 蓝白圆点！改为**暗黑棱镜磨砂卡片按钮**（选中态流金/电青精细双边框 + 左侧竖光条 + 悬停微抬升动效）；
   - 标题页采用**左文右景非对称编辑排版**：左侧 52% 清晰承载 `LATTICEBREAK` 建筑感大写字标（拉大字距）、中文副标、3 张带 **`chassis-{0,1,2}.jpg`** 圆形/八角暗黑徽章的底盘卡、分段式模式切换胶囊（`8:00 ARCADE` / `DAILY SEED`）、醒目 `PLAY` 主按钮与 `CODEX [C]` 次按钮；右侧通透透出 **`title-bg.jpg`** 叠加在实时呼吸的 WebGL2 弹性晶格之上（同步更新 `web/vite.config.ts` 检测 `./public/art/title-bg.jpg`，并保留图片缺失时的零报错降级）。
2. **局内微引导、当前构筑栏与暂停菜单**：
   - **前 12 秒无痛微引导**（仅人类玩家开局、带 `?bot=` 自动跳过）：底部极细一行半透明提示 `WASD MOVE · LET SHARDS CLUSTER · SPACE TO SNAP-DETONATE`，玩家完成首次连锁或满 12 秒后优雅淡出；
   - **底部极简已装备构筑条**（仅显示当前已选武器/进化缩略徽章与 Rank，占屏 `< 2.5%`，不破 HUD 总占屏 `<= 8%` 红线）；
   - **升级 3 选 1 卡片精修**：按类别（Weapon 青 / Module 银蓝 / Resonance Evolution 流金流光）区分精雕边框与几何图标，保留一键 `[1][2][3]` 选卡与 `[C]` 查看全部 8 组共鸣图鉴；
   - **`[Esc]` 暂停遮罩 + `[M]` 静音快捷键**：暂停时冻结仿真步进，提供主音量 / 音乐音量滑条、继续、重开、返回标题。

---

## Step 4 · 动态程序化暗黑电音脉冲 + 立体声声像（`web/src/audio/synthAudio.ts`）

保持 **0 外部音频文件**，全部 Web Audio API 实时合成：
1. **124 BPM 动态暗黑合成器律动（Procedural Dark-Synth Pulse）**：
   - 使用轻量前瞻调度器（lookahead `100ms`），基于 D 小调低音循环（`D2 - D2 - F2 - G2 / A1`）随游戏强度分层渐变解锁：
     - **Base Layer（Act I 起）**：低通滤波暗涌 Sub-Bass 十六分音符脉冲；
     - **Drive Layer（Act II 或倍率 `>= 8×`）**：紧绷电子底鼓（4-on-the-floor kick）+ 极克制高频金属踩镲；
     - **Overclock Layer（Act III–IV 或倍率 `>= 20×`）**：D 小调阴郁电音琶音副旋律；
   - 暂停 / 升级选卡 / 标题页时平滑将音乐低通滤波截止频率压低至 `350 Hz`（沉浸式水下感），绝不刺耳突兀；支持 `[M]` 随时静音。
2. **立体声定位与噪声冲击层**：
   - 为主要 SFX（开火、击杀、连锁、光门爆裂）增加轻量 `StereoPannerNode`（或使用共享共享白噪声缓冲 + 带通滤波扫频增强 Phase-Snap 与光门/Boss 破盾的空气撕裂质感），依然严守 `32` 声部硬上限 + `DynamicsCompressorNode` 防削波 + 零起止 No-Click 包络。

---

## Step 5 · 门禁更新与 GPT 自主对抗自审清单

1. **包体门禁调整**（`scripts/check.mjs`）：
   - `wasm` gzip 预算仍锁死 **`< 150 KB`**；
   - `dist/latticebreak-itch.zip` 预算调整为 **`< 1,800 KB`**（仅打包运行必需的 `title-bg.jpg` + `chassis-{0,1,2}.jpg`，商店封面 `itch-cover.png` / `social-og.png` 放 `docs/storefront/` 而不打进 HTML5 ZIP，保持网页秒开！）。
2. **必补回归单测**（`crates/sim-core/src/lib.rs`）：
   - `refraction_gate_spawns_and_detonates_on_pass`：验证光门生成、穿越引爆、清弹、撒晶屑与晶格冲击；
   - `anomaly_bounty_core_grants_reward_on_kill`：验证限时异常晶核生成、2.5× 连锁易伤与击破奖励；
   - 保持 `14+` 原有单测 + 新单测 100% 全绿、`replay-check` 比特级一致、`sim-cli sweep --runs 20 --profile all --assert-balance` 全部走廊 **PASS**（若光门/异常事件略微拉高胜率，请实调刷新/数值维持平衡走廊达标！）。
3. **自主对抗自审（全部 PASS 后回交主控）**：
   - 检查 0 外部 Rust crate、0 前端运行时依赖、0 `SharedArrayBuffer`、0 墙钟调用、`#FF2E5B` 仅限 Layer 3；
   - 运行 `node scripts/check.mjs release` 全绿；
   - 用本机无头 Chrome 实拍检查首页 `/`（确认 `title-bg.jpg` + 3 枚底盘徽章无破图、无原生 radio 圆点、0 console/WebGL 报错）与 Act III/IV 实机图（确认拖尾、四幕色温、光门/护盾清晰可读）。
   - 保持主仓干净，改动留在 `m2` worktree 的 `git add -A` 暂存态，不绕过 1Password 签名。
