//! Active lattice forces and the four persistent Act rules. Combat stays independent of visuals.
use crate::{
    builds::{ChassisId, CONTRACT_IDS, CONTRACT_MIRROR, CONTRACT_TIME, CONTRACT_WELL},
    config::{ARENA_H, ARENA_W, COL_DECAY_CYAN, FIXED_DT},
    protocol::{
        AudioEventKind, GamePhase, InputFrame, UpgradeChoice, INPUT_MANUAL_AIM, INPUT_PULL,
    },
    world::{RunMode, World},
};

pub(crate) const WELL_CENTER: (f32, f32) = (ARENA_W * 0.5, ARENA_H * 0.5);
const PULL_REACH: f32 = 320.0;

#[derive(Default)]
pub(crate) struct FractureState {
    pub bits: u32,
    pub time_scale: f32,
    pub moving: bool,
    pub pull_anchor: (f32, f32),
    pub pull_hold_ticks: u32,
    pub pull_exhausted: bool,
    pub pull_release: bool,
    pub last_snap: u32,
    pub snap_chain: u32,
    pub volley_clock: f32,
}

impl World {
    pub fn contract_bits(&self) -> u32 {
        self.fracture.bits
    }

    pub(crate) fn has_contract(&self, id: u32) -> bool {
        self.contract_bits() & (1 << (id - CONTRACT_IDS[0])) != 0
    }

    pub fn debug_set_contract(&mut self, id: u32) {
        if !CONTRACT_IDS.contains(&id) || self.has_contract(id) {
            return;
        }
        self.fracture.bits |= 1 << (id - CONTRACT_IDS[0]);
        if id == CONTRACT_MIRROR {
            for i in 0..self.bullets.len {
                self.bullets.rebounds[i] = if self.bullets.team[i] == 0 { 2 } else { 1 };
            }
        }
    }

    pub(crate) fn offer_contract(&mut self) {
        let mut available = [0; 4];
        let mut len = 0;
        for id in CONTRACT_IDS {
            if !self.has_contract(id) {
                available[len] = id;
                len += 1;
            }
        }
        // The normal campaign always has at least two left. A debug-forced contract
        // may leave one (or none) at Act IV; never offer a duplicate in that case.
        if len == 0 {
            return;
        }
        self.upgrade_choices.fill(UpgradeChoice::default());
        for i in 0..len.min(2) {
            let pick = i + self.rng.range_usize(len - i);
            available.swap(i, pick);
            self.upgrade_choices[i] = UpgradeChoice {
                item_id: available[i],
                kind: 3,
                next_rank: 1,
                ..UpgradeChoice::default()
            };
        }
        self.levelup_resume = self.phase;
        self.phase = GamePhase::LevelUp;
        self.push_audio(AudioEventKind::LevelUp, self.level as f32, 1.0);
    }

    pub(crate) fn step_fracture(&mut self, input: InputFrame) {
        self.fracture.moving = input.move_x.abs() + input.move_y.abs() >= 0.1;
        let target = if self.has_contract(CONTRACT_TIME) && !self.fracture.moving {
            0.32
        } else {
            1.0
        };
        self.fracture.time_scale += (target - self.fracture.time_scale) * 0.18;
        self.fracture.pull_release = false;
        let held = input.flags & INPUT_PULL != 0;
        if !held {
            self.fracture.pull_exhausted = false;
        }
        let chassis_energy = if self.loadout.chassis == ChassisId::AetherVortex {
            1.5
        } else {
            1.0
        };
        if held && !self.fracture.pull_exhausted && self.pull_energy > 0.05 {
            let (dx, dy) = if input.flags & INPUT_MANUAL_AIM != 0 {
                (input.aim_x - self.player_x, input.aim_y - self.player_y)
            } else {
                let (sin, cos) = self.player_aim_angle.sin_cos();
                (220.0 * cos, 220.0 * sin)
            };
            let scale = PULL_REACH / dx.hypot(dy).max(PULL_REACH);
            self.fracture.pull_anchor = (
                (self.player_x + dx * scale).clamp(16.0, ARENA_W - 16.0),
                (self.player_y + dy * scale).clamp(16.0, ARENA_H - 16.0),
            );
            self.fracture.pull_hold_ticks += 1;
            self.pull_energy = (self.pull_energy - 0.95 / (144.0 * chassis_energy)).max(0.0);
            let (x, y) = self.fracture.pull_anchor;
            let (radius, force) = self.pull_tuning();
            self.lattice
                .apply_implosive_force(x, y, 6.5 * force, radius * 0.8);
        } else {
            if !held || self.fracture.pull_hold_ticks > 0 {
                self.fracture.pull_release = self.fracture.pull_hold_ticks >= 15;
                if self.fracture.pull_release {
                    let (x, y) = self.fracture.pull_anchor;
                    let (radius, force) = self.pull_tuning();
                    self.lattice
                        .apply_explosive_force(x, y, 32.0 * force, radius * 0.82);
                    self.particles
                        .emit(x, y, 0.0, 0.0, 34.0, 0.32, 0.0, COL_DECAY_CYAN, 7);
                    self.push_audio(AudioEventKind::LatticePull, force, Self::arena_pan(x));
                }
                self.fracture.pull_hold_ticks = 0;
            }
            // Release and re-press at any charge; don't stutter between on/off at empty.
            self.fracture.pull_exhausted = held;
            let recharge = if self.run_mode == RunMode::ZeroGun {
                68.0
            } else {
                96.0
            };
            self.pull_energy = (self.pull_energy + 1.0 / recharge).min(1.0);
        }
        if self.has_contract(CONTRACT_WELL) {
            self.lattice
                .apply_implosive_force(WELL_CENTER.0, WELL_CENTER.1, 3.4, 275.0);
        }
    }

    pub(crate) fn pull_tuning(&self) -> (f32, f32) {
        let (mut radius, force) = if self.loadout.chassis == ChassisId::AetherVortex {
            (350.0, 1.55)
        } else {
            (250.0, 1.0)
        };
        if self.run_mode == RunMode::ZeroGun {
            radius *= 1.35;
        }
        (radius, force)
    }

    pub(crate) fn steer_shard(&mut self, i: usize, well: bool, radius: f32, force: f32) {
        let (x, y) = (self.shards.x[i], self.shards.y[i]);
        if well {
            let (dx, dy) = (WELL_CENTER.0 - x, WELL_CENTER.1 - y);
            let strength = 17.0 / dx.hypot(dy).max(32.0);
            self.shards.vx[i] += dx * strength;
            self.shards.vy[i] += dy * strength;
        }
        if self.fracture.pull_hold_ticks == 0 && !self.fracture.pull_release {
            return;
        }
        let (ax, ay) = self.fracture.pull_anchor;
        let (dx, dy) = (ax - x, ay - y);
        let d2 = dx * dx + dy * dy;
        if d2 >= radius * radius {
            return;
        }
        let compression = if self.fracture.pull_release { 2.2 } else { 1.0 };
        // A damped target velocity coasts quickly at range but settles at the well instead of orbiting it.
        let response = 0.32;
        let target = (610.0 * force * compression) / d2.sqrt().max(35.0);
        self.shards.vx[i] += response * (dx * target - self.shards.vx[i]);
        self.shards.vy[i] += response * (dy * target - self.shards.vy[i]);
        if self.loadout.chassis == ChassisId::AetherVortex {
            self.shard_cut(i, x, y);
        }
    }

    fn shard_cut(&mut self, i: usize, x: f32, y: f32) {
        let (vx, vy) = (self.shards.vx[i], self.shards.vy[i]);
        let speed2 = vx * vx + vy * vy;
        if speed2 < 250.0 * 250.0 {
            return;
        }
        let (dx, dy) = (vx * FIXED_DT, vy * FIXED_DT);
        let mut hit = None;
        self.enemy_hash
            .query_rect_for_radius(x, y, 55.0 + speed2.sqrt() * FIXED_DT, |e| {
                if hit.is_some() || self.enemies.hp[e] <= 0.0 {
                    return;
                }
                let (ex, ey) = (self.enemies.x[e] - x, self.enemies.y[e] - y);
                let t = ((ex * dx + ey * dy) / (speed2 * FIXED_DT * FIXED_DT)).clamp(0.0, 1.0);
                if (ex - dx * t).powi(2) + (ey - dy * t).powi(2)
                    <= (self.enemies.radius[e] + 4.0).powi(2)
                {
                    hit = Some(e);
                }
            });
        if let Some(e) = hit {
            self.combat_hit(
                e,
                12.0 * self.loadout.damage_multiplier(self.level) * FIXED_DT,
                false,
            );
        }
    }

    pub(crate) fn bend_bullet(&mut self, i: usize, center: (f32, f32), r: f32, force: f32) {
        let (dx, dy) = (center.0 - self.bullets.x[i], center.1 - self.bullets.y[i]);
        let d2 = dx * dx + dy * dy;
        if d2 >= r * r {
            return;
        }
        let (vx, vy) = (self.bullets.vx[i], self.bullets.vy[i]);
        // Turn toward the well using the perpendicular of the current velocity.
        // Normalize the small turn so a sustained pull never accelerates an enemy bolt.
        let turn = force * (vx * dy - vy * dx) / (vx.hypot(vy).max(1.0) * r);
        let norm = (1.0 + turn * turn).sqrt();
        self.bullets.vx[i] = (vx - vy * turn) / norm;
        self.bullets.vy[i] = (vy + vx * turn) / norm;
    }

    pub(crate) fn enemy_fire_period(&self, ticks: i32) -> i32 {
        if self.has_contract(CONTRACT_TIME) && self.fracture.moving {
            ((ticks as f32) / 1.15).round() as i32
        } else {
            ticks
        }
    }

    pub(crate) fn chain_hop_radius(&self) -> f32 {
        self.loadout.chain_hop_radius()
            * if self.has_contract(CONTRACT_WELL) {
                1.22
            } else {
                1.0
            }
    }

    pub(crate) fn add_score(&mut self, points: f32) {
        let scale = if self.has_contract(CONTRACT_WELL) {
            1.35
        } else {
            1.0
        };
        self.score = self.score.saturating_add((points * scale) as u32);
    }
}
