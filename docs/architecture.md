# 架构与核心玩法规格（LATTICEBREAK）

![Visual System & Procedural SDF Taxonomy](assets/visual-system.png)

## 1. 核心玩法循环：碎晶二选一（The Shard Dilemma）

- **每 3 秒一次主动抉择**：击杀敌人掉落停留 `8.0 秒` 的不稳定晶屑（Volatile Shards）。
  - **路径 A（Orbit Absorb）**：靠近 `96 px` 吸入轨道环 → 稳健获得 100% XP 与小幅倍率递增。
  - **路径 B（Phase-Snap 闪现穿刺引爆）**：`Space / Shift / RMB` 瞬移 `190 px`（`150 ms` 无敌帧），引爆 `120 px` 半径内的流金晶群 → 触发 **2-Tick 错峰连锁波前**，连锁期间造成高额穿透伤害、**对 Boss 护盾 3× 破甲**、**消除波前内敌方弹幕**、注入晶格爆炸冲击波，单次连锁 `>= 40` 晶时回复 1 格护盾并触发 `33 ms` 顿帧；单次初始引爆 `>= 25` 晶立即返还 `45%` 闪现冷却。
- **反拖延张力**：Act III 引入 `SHARD SIPHON`（紫晶旋涡），会主动吸食场上未引爆晶屑回血膨胀，击杀后返还 `150%` 过载晶屑。

## 2. 8 分钟四幕街机节奏与数学校验

![Quantitative Design & Simulation Validation](assets/math-curves.png)

- **四幕结构**：
  - `Act I (0:00–2:00)` Calibration：`SwarmDrifter` + `PrismSplitter`，10–15 秒首升 Lv.2。
  - `Act II (2:00–4:00)` Refraction：加入 `HexOrbiter`、`BeamLancer`（`>=600 ms` 猩红预警）与 `3:45` 中 Boss `HEX-WEAVER`。
  - `Act III (4:00–6:30)` Critical Mass：加入 `ShardSiphon` 与高密度混合潮（实体峰值 `~10,460`，远低于 `16,384` SoA 硬上限）。
  - `Act IV (6:30–8:00)` Lattice Collapse：终局三阶段 Boss `THE MONOLITH PRISM`（护盾普通减伤 60%、连锁 3× 破甲）；击破通关并支持续战 Endless Overclock。
- **防雪球经济曲线**：`XP(L) = round(20 + 22L + 16.5L²)`；伤害采用有界幂律成长 + 共鸣进化节点跃迁，杜绝传统 Bullet Heaven 后期指数雪崩。

## 3. 构筑矩阵（3 底盘 × 5 武器 × 15 模块 × 8 共鸣进化）

权威 ID 定义位于 `crates/sim-core/src/builds.rs`，前端内置共鸣图鉴文案镜像位于 `web/src/ui/codexData.ts`：
- **3 底盘**：`VECTRA-01 (0)` · `AETHER-VORTEX (1)` · `GLASS-EDGE (2)`。
- **5 武器（`1..=5`）**：`Prism Lance`、`Orbit Saw`、`Arc Whip`、`Pulse Mortar`、`Flak Scatter`。
- **15 模块（`101..=115`）**：覆盖折射分裂、引力拖尾、连锁扩距、内爆聚怪、反弹、时缓、护盾反击等力学改写。
- **8 共鸣进化（`201..=208`）**：`Kaleidoscope Ray`、`Event Horizon`、`Tesla Lattice`、`Singularity Collapse`、`Ricochet Storm`、`Bullet Time Ripple`、`Supercritical Halo`、`Aegis Nova`（选卡界面实时提示配对，无需查外部 Wiki）。

## 4. 仿真内存布局与渲染/声学管线

- **预分配 SoA 内存**：总静态 RAM 约 **`2.09 MB`**（Enemies 4096 · Shards 4096 · Bullets 4096 · Particles 8192 · Lattice 64×36=2304 节点 · 3× Counting-Sort 空间哈希 · 16,384 GPU 实例缓冲），运行期 **0 次堆扩容**，10,000 实体峰值每帧仅零拷贝上传 **`418.2 KB`**。
- **弹性晶格稳定条件**：边界固定 + 2×2 内锚（`k=0.008, b=0.035`）+ 只拉不推结构弹簧（`k=0.28, b=0.06, rest×0.95`）+ 速度上限 `24 px/tick` + 位移硬限 `75 px`，经 20× 同步超爆压测验证 0 NaN、4 秒内回稳。
- **5-Pass WebGL2 管线**：`Pass 0` 应变晶格线 → `Pass 1` 单 Draw Call 9 形状 2D SDF（`fwidth` 抗锯齿，Tier 3 猩红威胁最后压层）→ `Pass 2–3` 3 级 Dual-Kawase Bloom → `Pass 4` ACES Filmic + 受击/大连锁色差。
- **零文件 Web Audio 合成器**：3 总线汇入共享 `DynamicsCompressorNode`（`0.72` 主增益硬顶）、`32` 声部池、`35 ms` 同类重触发保护、严格零起止无爆音包络，以及 `ChainHop` 驱动的 D 小调五声音阶上行玻璃琶音。
