# Task Spec · WP-02：3 底盘 × 5 武器 × 15 模块 × 8 共鸣进化

- **状态**：`① 立项定稿`（建议在 `WP-01` 合入后执行，或基于同一基线清晰拆分）
- **归属文件**：
  - `crates/sim-core/src/builds.rs`（派生属性辅助函数与底盘差异）
  - `crates/sim-core/src/world.rs`（`step_weapons`、`step_player`、`step_shards_and_chains`、`step_bullets` 战斗钩子）
  - `crates/sim-core/src/render_pack.rs`（轨道刃、电弧、超临界光环等视觉打包，复用既有 9 种 SDF 形状，严禁占用 Tier 3 `#FF2E5B`）
  - `crates/sim-core/src/lib.rs`（武器/模块/进化行为单测）
- **禁止触碰**：`protocol.rs` 字节布局、`builds.rs` 与 `web/src/ui/codexData.ts` 已冻结的物品 ID（`1..=5`, `101..=115`, `201..=208`）。

---

## 需求规格

### 1. 3 种底盘物理差异
- `Vectra01 (0)`：4 HP，均衡默认参数。
- `AetherVortex (1)`：4 HP，自带持续微型内爆引力（半径 `160 px` 将路过晶屑柔和拖成彗星尾聚团，不直接吞噬，方便玩家拐弯后一口气 Snap 引爆）。
- `GlassEdge (2)`：2 HP，`+35%` Snap/擦弹半径，`2×` Overclock 倍率增速。

### 2. 5 种核心武器（`1..=5`，每级 Rank 1–5 均生效）
1. **`WPN_PRISM_LANCE (1)`**：高速穿透针；Rank 3 升级为双发微散射，Rank 5 升级为三发。
2. **`WPN_ORBIT_SAW (2)`**：`1 + rank` 枚公转轨道刃围绕玩家切割（半径 `68 px`），直接用 `enemy_hash` 判定周期性伤害并打包为 `ShapeId::Diamond` 实例。
3. **`WPN_ARC_WHIP (3)`**：每 `0.75s` 自动锁定最近敌人并连锁跳电 `2 + rank` 个邻近目标，生成青色粒子弧线。
4. **`WPN_PULSE_MORTAR (4)`**：每 `1.6s` 抛射重型缓速冲击弹，命中或到期发生 `110 px` AoE 爆炸并向晶格施加 `apply_explosive_force`。
5. **`WPN_FLAK_SCATTER (5)`**：近距扇形发射 `4 + rank` 颗短寿弹片，附带显著击退速度分量。

### 3. 15 种改造模块（`101..=115`）
确保 `builds.rs` 中全部 15 个模块至少有一条可测量的战斗或物理生效路径（不允许空壳模块）：
- `RefractorSplit (101)`：友方弹命中未引爆晶屑时折射 2 枚快速子射线并小幅推升连锁准备度；
- `GravityTether (102)`：随移动拖拽 `140 + 20*rank` 内晶屑聚团；
- `StaticOverload (103)`：扩大连锁跳距并增伤；
- `ImplosionCore (104)`：Mortar 与大连锁前先施加短暂聚怪内吸；
- `KineticRebound (105)`：友方弹碰竞技场四壁最多反弹 `rank` 次；
- `ChronoFracture (106)`：连锁激活期间使 `260 px` 内敌弹减速 `15% * rank`（最低 `0.35×`）；
- `SiphonBane (107)`：延长晶屑寿命 `+2s * rank`，提升连锁爆伤；
- `MirrorAegis (108)`：每累计 `30 - 3*rank` 次擦弹回复 1 HP；
- `SnapCapacitor (109)`：降低 Phase-Snap 冷却 `10% * rank`；
- `ChainAmplifier (110)`：已接入 Snap/Hop 半径加成；
- `ShardPrismMag (111)`：扩大 Orbit 吸收半径 `+18% * rank`；
- `OverclockDrive (112)`：加快倍率增长 `+20% * rank`；
- `PierceLens (113)`：已接入穿透数加成；
- `VelocityCoil (114)`：提升全武器射速 `+12% * rank`；
- `VortexWake (115)`：Phase-Snap 路径中点施加一次内爆引力将周边晶屑收拢。

### 4. 8 组二元共鸣进化（`201..=208`）
当 `loadout.has_evolution(id)` 为真时激活对应质变：
- `201 Kaleidoscope Ray`：Prism Lance 击中晶屑直接折射 3 道瞬发高伤射线并点燃单枚晶屑；
- `202 Event Horizon`：Orbit Saw 期间吸收的晶屑形成旋转护盾，下次 Phase-Snap 一次性沿前方扇面甩出并引爆；
- `203 Tesla Lattice`：每次 `ChainHop` 自动向 `130 px` 内至多 3 名敌人拉出电弧追加伤害；
- `204 Singularity Collapse`：Pulse Mortar 先强力内吸 `0.6s` 再触发 `1.8×` 二次反爆；
- `205 Ricochet Storm`：Flak 弹片可直接击毁敌弹且反弹加速 `1.4×`；
- `206 Bullet Time Ripple`：连锁 `>= 30` 触发 `0.7s` 全场敌弹 `0.35×` 慢放；
- `207 Supercritical Halo`：倍率 `>= 25×` 时机体周围 `88 px` 持续电离灼烧并使被烧死杂兵多掉 1 晶；
- `208 Aegis Nova`：20 次擦弹回 1 盾，破盾瞬间全屏消弹并释放大晶格冲击波。

---

## 必补回归单测（`crates/sim-core/src/lib.rs`）

1. `all_five_weapons_deal_damage`：逐一装备 5 把武器在测试场跑 180 ticks，断言均造成有效伤害。
2. `all_eight_evolutions_unlock_and_activate`：验证 `EVOLUTION_RECIPES` 全部 8 组满足条件时能被 `roll_choices()` 推出且激活后无 panic / NaN。
3. `determinism_holds_with_full_build_matrix`：满构筑随机种子跑 1800 ticks 两次校验 `state_checksum()` 完全一致。

## 验收门禁

```bash
node scripts/check.mjs full
```
