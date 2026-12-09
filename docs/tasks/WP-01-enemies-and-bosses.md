# Task Spec · WP-01：6 类敌人 AI 状态机与双 Boss 机制

- **状态**：`① 立项定稿` → 待交开发窗口在独立 worktree 执行
- **归属文件**：
  - `crates/sim-core/src/world.rs`（`step_enemies` 及相关辅助方法）
  - `crates/sim-core/src/director.rs`（按需微调 Boss 护卫刷怪节奏）
  - `crates/sim-core/src/render_pack.rs`（仅新增必要表现状态，不破 ABI）
  - `crates/sim-core/src/lib.rs`（补充 WP-01 行为回归单测）
- **禁止触碰**：`protocol.rs` 结构体字段布局、`wasmBridge.ts` 偏移、不得引入外部 crate、不得在 `step()` 内动态堆分配。

---

## 需求规格

### 1. 常规与精英敌（5 类）
1. **`SwarmDrifter`（燕尾蜂群）**
   - 保持追踪玩家，同时经 `enemy_hash` 查询 `22 px` 内邻近同类施加轻度分离力（Boids separation），避免蜂群坍缩成单一像素点。
2. **`HexOrbiter`（六边形环绕炮台）**
   - 在 `260–340 px` 距离切向环绕游走（过近后撤、过远靠近）；
   - 射击前进入 `ai_state = 1` 蓄力预警 `>= 0.55 s`（`state_timer`），完成后发射 6 向猩红慢弹并重置。
3. **`PrismSplitter`（双菱分裂体）**
   - 稳步逼近，保持现有死亡分裂为 `3` 只 `SwarmDrifter` + `5` 枚紧凑晶屑的逻辑；
   - 在 `render_pack.rs` 中为其提供随生命/脉冲轻微旋转的视觉识别。
4. **`BeamLancer`（猩红射线冲锋针）**
   - `ai_state = 0`：接近至距玩家 `<= 480 px` 后切入 `ai_state = 1`；
   - `ai_state = 1`（**强制预警 `>= 0.60 s`**）：原地急停，锁定 `aux_angle` 朝向玩家，`state_timer` 递增至 `0.60 s`（`render_pack.rs` 已内置渲染 `ShapeId::TelegraphBeam`）；
   - `ai_state = 2`（**高速穿刺**）：沿 `aux_angle` 以 `950 px/s` 冲锋 `0.45 s`，沿途发射低透明余烬粒子；结束或撞墙后切回 `ai_state = 0` 并进入 `1.4 s` 冷却。
5. **`ShardSiphon`（紫晶虹吸者 — 生态核心博弈点）**
   - 经 `shard_hash` 寻找最近未引爆晶屑（`state != 2`）并移动靠近；
   - 半径 `140 px` 内对未引爆晶屑施加内吸力并调用 `lattice.apply_implosive_force`（节流避免每帧过强）；
   - 接触晶屑（`< 18 px`）时吞噬之：`eaten_shards += 1`，回复 `4%` 最大生命，半径平滑增长（上限 `32 px`）；每吞噬 10 枚释放一圈 8 向猩红弹环；
   - 死亡时按已实现逻辑返还 `150%` 过载晶屑（上限 24 枚）。

### 2. 双 Boss 状态机
1. **Mid-Boss `HEX-WEAVER`（3:45）**
   - 周期性在周围交替释放旋转双层 8 向弹幕阵 + 召唤 2 只 `PrismSplitter` 为玩家提供连锁燃料；
   - 击杀时直接额外赋予玩家大量 XP（保证必触发一次升级/进化选择）。
2. **Final Boss `THE MONOLITH PRISM`（6:30）**
   - **Phase 1（护盾 `> 0`）**：缓慢巡航 + 周期旋转 12 向猩红弹幕；护盾维持 `0.4×` 常规伤 / `3.0×` 连锁破甲机制；
   - **Phase 2（护盾归零且 HP `> 45%`）**：间歇施加全屏中心引力拉扯晶格（`apply_implosive_force`）并召 1 只 `ShardSiphon` + 若干 `PrismSplitter`；
   - **Phase 3（HP `<= 45%`）**：高频双螺旋弹幕星爆 + 更快的冲锋预警波；击杀进入 `GamePhase::Victory`。

---

## 必补回归单测（`crates/sim-core/src/lib.rs`）

1. `beam_lancer_telegraph_at_least_600ms`：验证 Lancer 在切入高速冲锋前必须在 `ai_state == 1` 停留 `>= 36` ticks（`600 ms`）。
2. `shard_siphon_steals_shards_and_refunds_on_death`：验证 Siphon 吞噬场内晶屑后 `eaten_shards` 增长、血量/半径上升，被击杀后产出过载晶屑。
3. `monolith_prism_three_phases_and_chain_shield_break`：验证终局 Boss 护盾受连锁伤害确为常规子弹的 `7.5×` 相对效率（`3.0 / 0.4`），破盾与击杀能触发 `Victory`。
4. 现有 5 个单测及 `replay-check` 保持 100% 比特级确定性通过。

## 验收门禁

```bash
node scripts/check.mjs full
```
