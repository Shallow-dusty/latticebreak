//! Player weapons, module hooks and resonance effects. All scratch space is fixed-size.

use core::f32::consts::TAU;

use crate::{builds::*, config::*, entities::BulletTeam, protocol::AudioEventKind, world::{RunMode, World}};

pub(crate) const LANCE: u8 = 0;
pub(crate) const FLAK: u8 = 1;
pub(crate) const MORTAR: u8 = 2;
const REFRACTED: u8 = 5;
pub(crate) const SINGULARITY: u8 = 6;
pub(crate) const SAW_RADIUS: f32 = 68.0;
pub(crate) const EVENT_SHIELD_RADIUS: f32 = 30.0;

pub(crate) fn ring_position(x: f32, y: f32, angle: f32, radius: f32) -> (f32, f32) {
    (x + angle.cos() * radius, y + angle.sin() * radius)
}

impl World {
    pub(crate) fn step_weapons(&mut self) {
        if self.run_mode == RunMode::ZeroGun {
            self.step_supercritical_halo();
            return;
        }
        let rate = 1.0 + 0.12 * self.loadout.rank_of(MOD_VELOCITY_COIL) as f32;
        self.weapon_fire_cd -= FIXED_DT;
        for cd in &mut self.weapon_cooldowns {
            *cd -= FIXED_DT;
        }
        let [lance, saw, arc, mortar, flak] = self.loadout.weapon_ranks;
        self.orbit_angle = (self.orbit_angle + 0.056 * rate).rem_euclid(TAU);
        if self.enemies.len == 0 && self.arena_events.bounty.is_none() {
            return;
        }

        let power = self.loadout.damage_multiplier(self.level);
        let aim = self.player_aim_angle;
        let player = (self.player_x, self.player_y);
        let pierce = 1 + self.loadout.rank_of(MOD_PIERCE_LENS);
        let mut fired = false;
        if lance > 0 && self.weapon_fire_cd <= 0.0 {
            self.weapon_fire_cd = 1.0 / ((4.1 + 0.42 * lance as f32) * rate);
            let count = 1 + (lance - 1) / 2;
            for n in 0..count {
                let a = aim + (n as f32 - (count - 1) as f32 * 0.5) * 0.09;
                self.friendly_shot(
                    LANCE,
                    ring_position(player.0, player.1, a, 14.0),
                    a,
                    840.0,
                    (24.0 + 3.5 * lance as f32) * power,
                    5.0,
                    85,
                    pierce,
                );
            }
            fired = true;
        }
        if saw > 0 && self.weapon_cooldowns[0] <= 0.0 {
            self.weapon_cooldowns[0] = 0.24 / rate;
            let count = saw + 1;
            for k in 0..count {
                let a = self.orbit_angle + k as f32 * (TAU / count as f32);
                let (x, y) = ring_position(player.0, player.1, a, SAW_RADIUS);
                self.combat_area(x, y, 16.0, (10.0 + 4.0 * saw as f32) * power, true, false);
            }
        }
        if arc > 0 && self.weapon_cooldowns[1] <= 0.0 {
            let mut visited = [usize::MAX; 7];
            let mut point = player;
            for k in 0..(2 + arc) as usize {
                let mut nearest = None;
                let reach = if k == 0 { 410.0_f32 } else { 170.0_f32 };
                let mut best = reach * reach;
                self.enemy_hash
                    .query_rect_for_radius(point.0, point.1, reach, |j| {
                        if self.enemies.hp[j] <= 0.0 || visited[..k].contains(&j) {
                            return;
                        }
                        let d2 = (self.enemies.x[j] - point.0).powi(2)
                            + (self.enemies.y[j] - point.1).powi(2);
                        if d2 < best {
                            best = d2;
                            nearest = Some(j);
                        }
                    });
                let Some(j) = nearest else {
                    if let Some(b) = self.arena_events.bounty {
                        if self.hit_bounty(
                            point.0,
                            point.1,
                            reach,
                            (34.0 + 7.0 * arc as f32) * power,
                            false,
                        ) {
                            self.arc_trace(point, (b.x, b.y));
                            fired = true;
                        }
                    }
                    break;
                };
                visited[k] = j;
                let to = (self.enemies.x[j], self.enemies.y[j]);
                self.arc_trace(point, to);
                self.combat_hit(j, (34.0 + 7.0 * arc as f32) * power, false);
                point = to;
                fired = true;
            }
            self.weapon_cooldowns[1] = 0.75 / rate;
        }
        if mortar > 0 && self.weapon_cooldowns[2] <= 0.0 {
            self.weapon_cooldowns[2] = 1.6 / rate;
            self.friendly_shot(
                MORTAR,
                player,
                aim,
                385.0,
                (70.0 + 20.0 * mortar as f32) * power,
                11.0,
                64,
                1,
            );
            fired = true;
        }
        if flak > 0 && self.weapon_cooldowns[3] <= 0.0 {
            self.weapon_cooldowns[3] = 0.63 / rate;
            let count = 4 + flak;
            for k in 0..count {
                let a = aim + (k as f32 / (count - 1) as f32 - 0.5) * 0.74;
                self.friendly_shot(
                    FLAK,
                    player,
                    a,
                    650.0,
                    (12.0 + 3.5 * flak as f32) * power,
                    4.0,
                    21,
                    pierce,
                );
            }
            fired = true;
        }
        if fired {
            self.push_audio(AudioEventKind::WeaponFire, 0.0, Self::arena_pan(player.0));
        }
        self.step_supercritical_halo();
    }

    fn step_supercritical_halo(&mut self) {
        if self.multiplier >= 25.0
            && self.loadout.has_evolution(EVO_SUPERCRITICAL_HALO)
            && self.tick % 6 == 0
        {
            let power = self.loadout.damage_multiplier(self.level);
            self.combat_area(self.player_x, self.player_y, 88.0, 7.0 * power, true, true);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn friendly_shot(
        &mut self,
        kind: u8,
        origin: (f32, f32),
        angle: f32,
        speed: f32,
        damage: f32,
        radius: f32,
        ttl: u16,
        pierce: u8,
    ) {
        if let Some(i) = self.bullets.spawn(
            BulletTeam::Player,
            kind,
            origin.0,
            origin.1,
            angle.cos() * speed,
            angle.sin() * speed,
            damage,
            radius,
            ttl,
            pierce,
        ) {
            self.bullets.rebounds[i] = if self.has_contract(CONTRACT_MIRROR) { 2 } else { self.loadout.rank_of(MOD_KINETIC_REBOUND) };
        }
    }

    pub(crate) fn combat_hit(&mut self, i: usize, damage: f32, chain: bool) {
        if Self::hit_enemy(&mut self.enemies, i, damage, chain) {
            self.on_boss_shield_break();
        }
    }

    fn combat_area(&mut self, x: f32, y: f32, r: f32, damage: f32, body: bool, halo: bool) {
        self.hit_bounty(x, y, r, damage, false);
        let enemies = &mut self.enemies;
        let mut broke = false;
        self.enemy_hash
            .query_rect_for_radius(x, y, r + if body { 46.0 } else { 0.0 }, |i| {
                let hit_r = r + if body { enemies.radius[i] } else { 0.0 };
                if enemies.hp[i] > 0.0
                    && (enemies.x[i] - x).powi(2) + (enemies.y[i] - y).powi(2) <= hit_r * hit_r
                {
                    broke |= Self::hit_enemy(enemies, i, damage, false);
                    if halo && enemies.hp[i] <= 0.0 && enemies.kind[i] < 5 {
                        enemies.halo_kill[i] = true;
                    }
                }
            });
        if broke {
            self.on_boss_shield_break();
        }
    }

    pub(crate) fn pull_enemies(&mut self, x: f32, y: f32, r: f32, strength: f32) {
        let e = &mut self.enemies;
        self.enemy_hash.query_rect_for_radius(x, y, r, |i| {
            let (dx, dy) = (x - e.x[i], y - e.y[i]);
            let d2 = dx * dx + dy * dy;
            if e.hp[i] > 0.0 && e.kind[i] < 5 && e.kind[i] != 3 && d2 < r * r {
                let gain = strength * (1.0 / d2.sqrt().max(12.0) - 1.0 / r);
                e.kx[i] += dx * gain;
                e.ky[i] += dy * gain;
            }
        });
        self.lattice.apply_implosive_force(x, y, strength * 0.09, r);
    }

    pub(crate) fn mortar_impact(&mut self, i: usize) -> bool {
        let (x, y) = (self.bullets.x[i], self.bullets.y[i]);
        let dmg = self.bullets.dmg[i];
        if self.bullets.kind[i] == SINGULARITY {
            self.combat_area(x, y, 140.0, dmg * 1.8, false, false);
            self.blast_visual(x, y, 140.0);
            true
        } else {
            let rank = self.loadout.rank_of(MOD_IMPLOSION_CORE);
            if rank > 0 {
                self.pull_enemies(x, y, 155.0, 110.0 + 38.0 * rank as f32);
            }
            self.combat_area(x, y, 110.0, dmg, false, false);
            self.blast_visual(x, y, 110.0);
            if self.loadout.has_evolution(EVO_SINGULARITY_COLLAPSE) {
                self.bullets.vx[i] = 0.0;
                self.bullets.vy[i] = 0.0;
                self.bullets.kind[i] = SINGULARITY;
                self.bullets.ttl[i] = 36;
                false
            } else {
                true
            }
        }
    }

    fn blast_visual(&mut self, x: f32, y: f32, r: f32) {
        self.lattice.apply_explosive_force(x, y, 21.0, r);
        self.particles
            .emit(x, y, 0.0, 0.0, r * 0.34, 0.25, 0.0, COL_DECAY_CYAN, 7);
    }

    pub(crate) fn refract(&mut self, i: usize) -> bool {
        let rank = self.loadout.rank_of(MOD_REFRACTOR_SPLIT);
        let kaleidoscope =
            self.bullets.kind[i] == LANCE && self.loadout.has_evolution(EVO_KALEIDOSCOPE_RAY);
        if self.shards.len == 0 || (!kaleidoscope && rank == 0) || self.bullets.kind[i] == REFRACTED
        {
            return false;
        }
        let (x, y) = (self.bullets.x[i], self.bullets.y[i]);
        let reach = self.bullets.radius[i] + 5.0;
        let mut shard = None;
        self.shard_hash.query_rect_for_radius(x, y, reach, |j| {
            if shard.is_none()
                && self.shards.state[j] != 2
                && (self.shards.x[j] - x).powi(2) + (self.shards.y[j] - y).powi(2) <= reach * reach
            {
                shard = Some(j);
            }
        });
        let Some(j) = shard else {
            return false;
        };
        let angle = self.bullets.vy[i].atan2(self.bullets.vx[i]);
        let dmg = self.bullets.dmg[i];
        if kaleidoscope {
            self.shards.state[j] = 2;
            self.shards.chain_hop[j] = 0;
            self.shards.chain_fire_tick[j] = self.tick + CHAIN_HOP_DELAY_TICKS;
            for spread in [-0.23, 0.0, 0.23] {
                let a = angle + spread;
                let (dx, dy) = (a.cos(), a.sin());
                let mut hit = None;
                let mut best = 260.0;
                self.enemy_hash
                    .query_rect_for_radius(x + dx * 130.0, y + dy * 130.0, 176.0, |k| {
                        let (tx, ty) = (self.enemies.x[k] - x, self.enemies.y[k] - y);
                        let at = tx * dx + ty * dy;
                        if self.enemies.hp[k] > 0.0
                            && at >= 0.0
                            && at < best
                            && (tx * dy - ty * dx).abs() <= self.enemies.radius[k] + 5.0
                        {
                            best = at;
                            hit = Some(k);
                        }
                    });
                self.arc_trace((x, y), (x + dx * best, y + dy * best));
                if let Some(k) = hit {
                    self.combat_hit(k, dmg * 1.28, false);
                }
            }
        } else {
            self.snap_cooldown = self.snap_cooldown.saturating_sub(2 * rank as u32);
            for spread in [-0.27, 0.27] {
                self.friendly_shot(
                    REFRACTED,
                    (x, y),
                    angle + spread,
                    1120.0,
                    dmg * (0.34 + 0.05 * rank as f32),
                    3.0,
                    22,
                    1,
                );
            }
        }
        true
    }

    pub(crate) fn arc_trace(&mut self, from: (f32, f32), to: (f32, f32)) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let angle = dy.atan2(dx);
        let length = (dx * dx + dy * dy).sqrt();
        let count = ((length / 13.0).ceil() as usize).clamp(2, 18);
        for k in 0..count {
            let t = k as f32 / (count - 1) as f32;
            self.particles.emit(
                from.0 + dx * t,
                from.1 + dy * t,
                0.0,
                0.0,
                3.4,
                0.14,
                angle,
                COL_DECAY_CYAN,
                1,
            );
        }
    }

    pub(crate) fn tesla_lattice(&mut self, x: f32, y: f32, damage: f32) {
        let mut targets = [usize::MAX; 3];
        let mut count = 0;
        self.enemy_hash.query_rect_for_radius(x, y, 130.0, |j| {
            if count < targets.len()
                && self.enemies.hp[j] > 0.0
                && (self.enemies.x[j] - x).powi(2) + (self.enemies.y[j] - y).powi(2) <= 16900.0
            {
                targets[count] = j;
                count += 1;
            }
        });
        for &j in &targets[..count] {
            self.arc_trace((x, y), (self.enemies.x[j], self.enemies.y[j]));
            self.combat_hit(j, damage, true);
        }
    }

    pub(crate) fn event_horizon_blocks(
        &mut self,
        x: f32,
        y: f32,
        bullet_radius: f32,
        d2: f32,
    ) -> bool {
        let count = self.stored_shards;
        if count == 0 || d2 > (EVENT_SHIELD_RADIUS + bullet_radius + 5.0).powi(2) {
            return false;
        }
        for k in 0..count {
            let a = -self.orbit_angle + k as f32 * (TAU / count as f32);
            let (sx, sy) = ring_position(self.player_x, self.player_y, a, EVENT_SHIELD_RADIUS);
            if (sx - x).powi(2) + (sy - y).powi(2) <= (5.0 + bullet_radius).powi(2) {
                self.stored_shards -= 1;
                return true;
            }
        }
        false
    }

    pub(crate) fn release_event_horizon(&mut self, aim: f32) {
        let count = core::mem::take(&mut self.stored_shards);
        for k in 0..count {
            if self.shards.len == MAX_SHARDS {
                break;
            }
            let angle = aim + (k as f32 / count.max(2) as f32 - 0.5) * 1.5;
            let (x, y) = ring_position(self.player_x, self.player_y, angle, 52.0 + 7.0 * k as f32);
            if let Some(j) = self.shards.spawn(
                x.clamp(16.0, ARENA_W - 16.0),
                y.clamp(16.0, ARENA_H - 16.0),
                0.0,
                0.0,
                0.0,
            ) {
                self.shards.state[j] = 2;
                self.shards.chain_fire_tick[j] = self.tick + 2 + u32::from(k / 4);
                self.shards.snap_origin[j] = self.tick;
            }
        }
    }

    pub(crate) fn vortex_wake(&mut self, x: f32, y: f32) {
        let r = 110.0 + 16.0 * self.loadout.rank_of(MOD_VORTEX_WAKE) as f32;
        self.lattice.apply_implosive_force(x, y, 17.0, r);
        let s = &mut self.shards;
        self.shard_hash.query_rect_for_radius(x, y, r, |j| {
            let (dx, dy) = (x - s.x[j], y - s.y[j]);
            let d2 = dx * dx + dy * dy;
            if s.state[j] != 2 && d2 < r * r {
                let p = 350.0 * (1.0 / d2.sqrt().max(8.0) - 1.0 / r);
                s.vx[j] += dx * p;
                s.vy[j] += dy * p;
            }
        });
    }

    pub(crate) fn add_overclock(&mut self, amount: f32) {
        self.multiplier = (self.multiplier + amount * self.loadout.gain_scale()).min(99.0);
    }

    pub(crate) fn aegis_nova(&mut self) {
        for i in 0..self.bullets.len {
            if self.bullets.team[i] == BulletTeam::Enemy as u8 {
                self.bullets.ttl[i] = 0;
            }
        }
        self.lattice
            .apply_explosive_force(self.player_x, self.player_y, 48.0, 550.0);
        self.particles.emit(
            self.player_x,
            self.player_y,
            0.0,
            0.0,
            145.0,
            0.42,
            0.0,
            COL_DECAY_GOLD,
            7,
        );
    }
}
