//! Core Fixed-Step (60Hz) Deterministic Simulation World.
//!
//! Vertical-slice playable combat loop is already wired end-to-end:
//!   - Player movement, auto/manual aim, Phase-Snap dash + i-frames + cooldown refund
//!   - 64x36 Elastic Warping Lattice impulses
//!   - 2-Tick staggered Chain Detonation wavefront + bullet canceling + AoE damage + boss 3x shield break
//!   - Counting-Sort Spatial Hash collision queries (0 heap allocations)
//!   - Anti-snowball XP curve + 3-card LevelUp choices + In-Game Resonance Codex hints
//!   - Built-in deterministic Bot profiles for headless QA & Devin T4 GPU demos
//!
//! See `AGENTS.md` for GPT Work Packages (WP-1..WP-6) to flesh out all enemy/boss AI patterns
//! and all 5 weapons x 15 modules x 8 resonance evolution behaviors.

use crate::bot::{choose_bot_upgrade, compute_bot_input, BotProfile};
use crate::builds::{ChassisId, Loadout};
use crate::chain::ChainEngine;
use crate::config::{
    xp_for_level, ARENA_H, ARENA_W, COL_DECAY_CYAN, COL_DECAY_GOLD, COL_SHARD_ARMED, FIXED_DT,
    MAX_AUDIO_EVENTS, MAX_ENEMIES, MAX_GPU_INSTANCES, MAX_SHARDS, PLAYER_ABSORB_R,
    PLAYER_GRAZE_R, PLAYER_HITBOX_R, PLAYER_MOVE_SPEED, PLAYER_SNAP_COOLDOWN, PLAYER_SNAP_DIST,
    PLAYER_SNAP_IFRAMES, RUN_DURATION_TICKS,
};
use crate::director::WaveDirector;
use crate::entities::{BulletPool, BulletTeam, EnemyKind, EnemyPool, ParticleRing, ShardPool};
use crate::lattice::WarpingLattice;
use crate::protocol::{
    AudioEvent, AudioEventKind, GamePhase, GpuInstance, HudSnapshot, InputFrame, UpgradeChoice,
    INPUT_MANUAL_AIM, INPUT_SNAP,
};
use crate::render_pack::pack_world_instances;
use crate::rng::Rng;
use crate::spatial_hash::SpatialHash;

pub struct World {
    pub seed: u64,
    pub tick: u32,
    pub phase: GamePhase,
    pub bot_profile: BotProfile,
    pub rng: Rng,

    // Player state
    pub player_x: f32,
    pub player_y: f32,
    pub player_aim_angle: f32,
    pub hp: u32,
    pub max_hp: u32,
    pub level: u32,
    pub xp: f32,
    pub xp_next: f32,
    pub score: u32,
    pub multiplier: f32,
    pub snap_cooldown: u32,
    pub player_iframes: u32,
    pub weapon_fire_cd: f32,
    pub graze_counter: u32,

    // Juice / feel state
    pub hitstop_ticks: u32,
    pub camera_trauma: f32,
    pub chroma_aberration: f32,

    // Subsystems (all pre-allocated -> zero runtime heap growth)
    pub loadout: Loadout,
    pub director: WaveDirector,
    pub lattice: WarpingLattice,
    pub chain: ChainEngine,
    pub enemies: EnemyPool,
    pub shards: ShardPool,
    pub bullets: BulletPool,
    pub particles: ParticleRing,
    pub enemy_hash: SpatialHash,
    pub shard_hash: SpatialHash,

    // Outbound ABI buffers (read zero-copy by JS/WebGL2/Audio)
    pub gpu_instances: Vec<GpuInstance>,
    pub gpu_instance_len: usize,
    pub audio_events: [AudioEvent; MAX_AUDIO_EVENTS],
    pub audio_event_len: usize,
    pub upgrade_choices: [UpgradeChoice; 3],
    pub hud: HudSnapshot,
}

impl World {
    pub fn new(seed: u64, chassis: ChassisId) -> Self {
        let mut world = Self {
            seed,
            tick: 0,
            phase: GamePhase::Playing,
            bot_profile: BotProfile::Off,
            rng: Rng::from_seed(seed),
            player_x: ARENA_W * 0.5,
            player_y: ARENA_H * 0.5,
            player_aim_angle: 0.0,
            hp: 4,
            max_hp: 4,
            level: 1,
            xp: 0.0,
            xp_next: xp_for_level(1),
            score: 0,
            multiplier: 1.0,
            snap_cooldown: 0,
            player_iframes: 0,
            weapon_fire_cd: 0.0,
            graze_counter: 0,
            hitstop_ticks: 0,
            camera_trauma: 0.0,
            chroma_aberration: 0.0,
            loadout: Loadout::new(chassis),
            director: WaveDirector::new(),
            lattice: WarpingLattice::new(),
            chain: ChainEngine::new(),
            enemies: EnemyPool::new(),
            shards: ShardPool::new(),
            bullets: BulletPool::new(),
            particles: ParticleRing::new(),
            enemy_hash: SpatialHash::with_capacity(MAX_ENEMIES),
            shard_hash: SpatialHash::with_capacity(MAX_SHARDS),
            gpu_instances: vec![GpuInstance::default(); MAX_GPU_INSTANCES],
            gpu_instance_len: 0,
            audio_events: [AudioEvent::default(); MAX_AUDIO_EVENTS],
            audio_event_len: 0,
            upgrade_choices: [UpgradeChoice::default(); 3],
            hud: HudSnapshot::default(),
        };
        world.reset(seed, chassis);
        world
    }

    pub fn reset(&mut self, seed: u64, chassis: ChassisId) {
        self.seed = seed;
        self.tick = 0;
        self.phase = GamePhase::Playing;
        self.rng = Rng::from_seed(seed);
        self.loadout = Loadout::new(chassis);
        self.max_hp = if chassis == ChassisId::GlassEdge { 2 } else { 4 };
        self.hp = self.max_hp;
        self.player_x = ARENA_W * 0.5;
        self.player_y = ARENA_H * 0.5;
        self.player_aim_angle = 0.0;
        self.level = 1;
        self.xp = 0.0;
        self.xp_next = xp_for_level(1);
        self.score = 0;
        self.multiplier = 1.0;
        self.snap_cooldown = 0;
        self.player_iframes = 0;
        self.weapon_fire_cd = 0.0;
        self.graze_counter = 0;
        self.hitstop_ticks = 0;
        self.camera_trauma = 0.0;
        self.chroma_aberration = 0.0;

        self.director.reset();
        self.lattice.reset();
        self.chain.reset();
        self.enemies.clear();
        self.shards.clear();
        self.bullets.clear();
        self.particles.clear();
        self.audio_event_len = 0;

        self.sync_hud();
        pack_world_instances(self);
    }

    #[inline]
    pub fn push_audio(&mut self, kind: AudioEventKind, param0: f32, param1: f32) {
        if self.audio_event_len < MAX_AUDIO_EVENTS {
            self.audio_events[self.audio_event_len] = AudioEvent {
                kind: kind as u32,
                param0,
                param1,
            };
            self.audio_event_len += 1;
        }
    }

    pub fn choose_upgrade(&mut self, slot: u32) {
        if self.phase != GamePhase::LevelUp {
            return;
        }
        let idx = (slot as usize).min(2);
        let item_id = self.upgrade_choices[idx].item_id;
        if item_id != 0 {
            self.loadout.apply_upgrade(item_id);
        }
        self.phase = if self.tick >= RUN_DURATION_TICKS {
            GamePhase::Endless
        } else {
            GamePhase::Playing
        };
        self.sync_hud();
    }

    pub fn debug_jump_wave(&mut self, act: u32) {
        let new_tick = self.director.jump_to_act(act);
        self.tick = new_tick;
        // Scale player level realistically for Act jump testing
        let target_lvl = match act {
            1 => 1,
            2 => 6,
            3 => 12,
            _ => 18,
        };
        while self.level < target_lvl {
            self.level += 1;
            self.xp_next = xp_for_level(self.level);
            let choices = self.loadout.roll_choices(&mut self.rng);
            self.loadout.apply_upgrade(choices[0].item_id);
        }
        self.sync_hud();
    }

    pub fn debug_spawn_shard_cluster(&mut self, cx: f32, cy: f32, count: u32) {
        for _ in 0..count {
            let ang = self.rng.range_f32(0.0, core::f32::consts::TAU);
            let rad = self.rng.range_f32(10.0, 220.0);
            let x = (cx + ang.cos() * rad).clamp(40.0, ARENA_W - 40.0);
            let y = (cy + ang.sin() * rad).clamp(40.0, ARENA_H - 40.0);
            self.shards.spawn(x, y, 0.0, 0.0, 2.0);
        }
        pack_world_instances(self);
    }

    /// Advances the deterministic simulation by one exact `1/60s` tick.
    pub fn step(&mut self, external_input: InputFrame, pack_render: bool) {
        self.audio_event_len = 0;

        if self.phase == GamePhase::LevelUp {
            if self.bot_profile != BotProfile::Off {
                let pick = choose_bot_upgrade(self, self.bot_profile);
                self.choose_upgrade(pick);
            } else {
                self.sync_hud();
                return;
            }
        }

        if self.phase != GamePhase::Playing && self.phase != GamePhase::Endless {
            self.sync_hud();
            return;
        }

        // Hitstop freezes combat ticks briefly for high-impact chains/breaks while decaying post-FX
        if self.hitstop_ticks > 0 {
            self.hitstop_ticks -= 1;
            self.decay_postfx();
            self.sync_hud();
            return;
        }

        let input = if self.bot_profile != BotProfile::Off {
            compute_bot_input(self, self.bot_profile)
        } else {
            external_input
        };

        self.tick += 1;
        if self.snap_cooldown > 0 {
            self.snap_cooldown -= 1;
        }
        if self.player_iframes > 0 {
            self.player_iframes -= 1;
        }

        // 1. Rebuild spatial hashes for O(N) neighborhood queries
        self.enemy_hash
            .rebuild(&self.enemies.x, &self.enemies.y, self.enemies.len);
        self.shard_hash
            .rebuild(&self.shards.x, &self.shards.y, self.shards.len);

        // 2. Player movement & Phase-Snap Dash
        self.step_player(input);

        // 3. Wave Director spawns enemies & bosses
        self.director.step(self.tick, &mut self.enemies, &mut self.rng);

        // 4. Auto/Manual weapons firing (WP-2 extends all 5 weapons & 8 evolutions!)
        self.step_weapons(input);

        // 5. Shards physics, Orbit Absorb vs Armed highlight, and 2-Tick Chain Detonation wavefront
        self.step_shards_and_chains();

        // 6. Bullets movement, enemy hit detection, player graze & hurt checks
        self.step_bullets();

        // 7. Enemies AI movement, player contact damage, Boss victory detection
        self.step_enemies();

        // 8. Elastic Warping Lattice & Visual Particles
        self.lattice.step();
        self.particles.step(FIXED_DT);
        self.decay_postfx();

        // 9. Update HUD snapshot & optionally pack GPU buffers
        self.sync_hud();
        if pack_render {
            self.lattice.pack_gpu_lines();
            pack_world_instances(self);
        }
    }

    fn step_player(&mut self, input: InputFrame) {
        let mut mx = input.move_x;
        let mut my = input.move_y;
        let mlen = (mx * mx + my * my).sqrt();
        if mlen > 1.0 {
            mx /= mlen;
            my /= mlen;
        }

        self.player_x = (self.player_x + mx * PLAYER_MOVE_SPEED * FIXED_DT)
            .clamp(24.0, ARENA_W - 24.0);
        self.player_y = (self.player_y + my * PLAYER_MOVE_SPEED * FIXED_DT)
            .clamp(24.0, ARENA_H - 24.0);

        // Aim direction: manual cursor OR smart nearest enemy
        if input.flags & INPUT_MANUAL_AIM != 0 {
            self.player_aim_angle =
                (input.aim_y - self.player_y).atan2(input.aim_x - self.player_x);
        } else if let Some(target_idx) = self.find_nearest_enemy(self.player_x, self.player_y, 750.0)
        {
            self.player_aim_angle = (self.enemies.y[target_idx] - self.player_y)
                .atan2(self.enemies.x[target_idx] - self.player_x);
        } else if mlen > 0.1 {
            self.player_aim_angle = my.atan2(mx);
        }

        // Phase-Snap Dash!
        if input.flags & INPUT_SNAP != 0 && self.snap_cooldown == 0 {
            let dir_x = if mlen > 0.1 { mx / mlen } else { self.player_aim_angle.cos() };
            let dir_y = if mlen > 0.1 { my / mlen } else { self.player_aim_angle.sin() };
            let prev_x = self.player_x;
            let prev_y = self.player_y;
            self.player_x = (self.player_x + dir_x * PLAYER_SNAP_DIST).clamp(24.0, ARENA_W - 24.0);
            self.player_y = (self.player_y + dir_y * PLAYER_SNAP_DIST).clamp(24.0, ARENA_H - 24.0);
            self.player_iframes = PLAYER_SNAP_IFRAMES;
            self.snap_cooldown = PLAYER_SNAP_COOLDOWN;

            // Ignite volatile shards at both midpoint and arrival point!
            let snap_r = self.loadout.snap_radius();
            let mid_x = 0.5 * (prev_x + self.player_x);
            let mid_y = 0.5 * (prev_y + self.player_y);
            let mut ignited = self.chain.ignite_snap(
                mid_x,
                mid_y,
                snap_r,
                self.tick,
                &mut self.shards,
                &self.shard_hash,
            );
            ignited += self.chain.ignite_snap(
                self.player_x,
                self.player_y,
                snap_r,
                self.tick,
                &mut self.shards,
                &self.shard_hash,
            );

            // Cooldown refund on big cluster snap (>=25 shards -> 45% refund!)
            if ignited >= 25 {
                self.snap_cooldown = (PLAYER_SNAP_COOLDOWN as f32 * 0.55) as u32;
            }

            // Physical wake into the warping lattice + shockwave ring particle
            self.lattice
                .apply_explosive_force(self.player_x, self.player_y, 34.0, 210.0);
            self.particles.emit(
                self.player_x,
                self.player_y,
                0.0,
                0.0,
                36.0,
                0.28,
                0.0,
                COL_DECAY_CYAN,
                7,
            );
            self.push_audio(AudioEventKind::PhaseSnap, ignited as f32, 1.0);
        }
    }

    fn step_weapons(&mut self, _input: InputFrame) {
        // TODO(gpt)[WP-2]: Expand to all 5 weapons (Orbit Saw, Arc Whip, Pulse Mortar, Flak Scatter)
        // and all 8 Resonance Evolutions defined in `builds.rs`.
        self.weapon_fire_cd -= FIXED_DT;
        if self.weapon_fire_cd > 0.0 || self.enemies.len == 0 {
            return;
        }
        let fire_rate = 3.8 + 0.45 * self.loadout.weapon_ranks[0] as f32;
        self.weapon_fire_cd = 1.0 / fire_rate;

        let dmg = 16.0 * self.loadout.damage_multiplier(self.level) * 0.65;
        let speed = 780.0;
        let ang = self.player_aim_angle;
        let pierce = 1 + self.loadout.rank_of(crate::builds::MOD_PIERCE_LENS);
        self.bullets.spawn(
            BulletTeam::Player,
            0,
            self.player_x + ang.cos() * 14.0,
            self.player_y + ang.sin() * 14.0,
            ang.cos() * speed,
            ang.sin() * speed,
            dmg,
            5.0,
            75,
            pierce,
        );
        self.push_audio(AudioEventKind::WeaponFire, 0.0, 0.35);
    }

    fn step_shards_and_chains(&mut self) {
        let snap_r = self.loadout.snap_radius();
        let snap_r2 = snap_r * snap_r;
        let absorb_r2 = PLAYER_ABSORB_R * PLAYER_ABSORB_R;
        let mut armed_count = 0u32;

        // Update shard drift, TTL, Orbit Absorb, and visual armed flag
        let mut i = 0;
        while i < self.shards.len {
            if self.shards.state[i] == 2 {
                i += 1;
                continue;
            }
            if self.shards.ttl[i] == 0 {
                self.shards.swap_remove(i);
                continue;
            }
            self.shards.ttl[i] -= 1;
            self.shards.x[i] =
                (self.shards.x[i] + self.shards.vx[i] * FIXED_DT).clamp(16.0, ARENA_W - 16.0);
            self.shards.y[i] =
                (self.shards.y[i] + self.shards.vy[i] * FIXED_DT).clamp(16.0, ARENA_H - 16.0);
            self.shards.vx[i] *= 0.90;
            self.shards.vy[i] *= 0.90;

            let dx = self.player_x - self.shards.x[i];
            let dy = self.player_y - self.shards.y[i];
            let d2 = dx * dx + dy * dy;

            // Orbit pull & absorb
            if d2 < absorb_r2 {
                let d = d2.sqrt().max(1.0);
                if d < 18.0 {
                    let xp_val = self.shards.xp_value[i];
                    self.shards.swap_remove(i);
                    self.grant_xp(xp_val);
                    self.multiplier = (self.multiplier + 0.05).min(99.0);
                    self.score = self.score.saturating_add((10.0 * self.multiplier) as u32);
                    self.push_audio(AudioEventKind::ShardAbsorb, self.multiplier, 0.3);
                    continue;
                } else {
                    let pull = 280.0;
                    self.shards.vx[i] += (dx / d) * pull * FIXED_DT * 6.0;
                    self.shards.vy[i] += (dy / d) * pull * FIXED_DT * 6.0;
                }
            }

            if self.snap_cooldown == 0 && d2 <= snap_r2 {
                self.shards.state[i] = 1;
                armed_count += 1;
            } else {
                self.shards.state[i] = 0;
            }
            i += 1;
        }
        self.hud.armed_shard_count = armed_count;

        // Rebuild shard hash right before chain wavefront step so queries are exact
        self.shard_hash
            .rebuild(&self.shards.x, &self.shards.y, self.shards.len);
        let hop_r = self.loadout.chain_hop_radius();
        self.chain
            .step(self.tick, hop_r, &mut self.shards, &self.shard_hash);

        if !self.chain.fired_this_tick.is_empty() {
            let fired_len = self.chain.fired_this_tick.len();
            let base_chain_dmg =
                42.0 * self.loadout.damage_multiplier(self.level) * (1.0 + 0.03 * self.multiplier);
            let blast_r = hop_r * 1.05;
            let blast_r2 = blast_r * blast_r;

            // Process each detonated shard (capped strictly at 64/tick!)
            for ev_idx in 0..fired_len {
                let ev = self.chain.fired_this_tick[ev_idx];
                // Chain detonated shards still award 125% Hyper-XP + score!
                self.grant_xp(ev.xp_value * 1.25);
                self.multiplier = (self.multiplier + 0.14).min(99.0);
                self.score = self
                    .score
                    .saturating_add((25.0 * self.multiplier * (1.0 + ev.hop as f32 * 0.15)) as u32);

                // AoE damage to enemies (3x multiplier against Boss fracture shields!)
                let mut boss_broke = false;
                let enemies = &mut self.enemies;
                self.enemy_hash
                    .query_rect_for_radius(ev.x, ev.y, blast_r, |eidx| {
                        if eidx < enemies.len {
                            let dx = enemies.x[eidx] - ev.x;
                            let dy = enemies.y[eidx] - ev.y;
                            if dx * dx + dy * dy <= blast_r2 {
                                enemies.hit_flash[eidx] = 3;
                                if enemies.shield[eidx] > 0.0 {
                                    enemies.shield[eidx] =
                                        (enemies.shield[eidx] - base_chain_dmg * 3.0).max(0.0);
                                    if enemies.shield[eidx] == 0.0 {
                                        boss_broke = true;
                                    }
                                } else {
                                    enemies.hp[eidx] -= base_chain_dmg;
                                }
                            }
                        }
                    });
                if boss_broke {
                    self.push_audio(AudioEventKind::BossBreak, 1.0, 1.0);
                    self.hitstop_ticks = self.hitstop_ticks.max(3);
                    self.camera_trauma = 1.0;
                }

                // Bullet-cancel enemy projectiles inside detonation wavefront!
                let mut bi = 0;
                while bi < self.bullets.len {
                    if self.bullets.team[bi] == 1 {
                        let dx = self.bullets.x[bi] - ev.x;
                        let dy = self.bullets.y[bi] - ev.y;
                        if dx * dx + dy * dy <= blast_r2 {
                            self.bullets.swap_remove(bi);
                            self.score = self.score.saturating_add(50);
                            continue;
                        }
                    }
                    bi += 1;
                }

                // Visual ring + golden decay sparks + elastic grid impulse (throttled for elegance)
                if ev_idx % 2 == 0 {
                    self.lattice.apply_explosive_force(ev.x, ev.y, 26.0, 165.0);
                    self.particles
                        .emit(ev.x, ev.y, 0.0, 0.0, 26.0, 0.24, 0.0, COL_SHARD_ARMED, 7);
                }
                for _ in 0..3 {
                    let ang = self.rng.range_f32(0.0, core::f32::consts::TAU);
                    let spd = self.rng.range_f32(90.0, 320.0);
                    self.particles.emit(
                        ev.x,
                        ev.y,
                        ang.cos() * spd,
                        ang.sin() * spd,
                        4.2,
                        0.22,
                        ang,
                        COL_DECAY_GOLD,
                        1,
                    );
                }
            }

            // Trigger pentatonic harmonic chain hop sound & budgeted juice (hitstop + trauma)
            self.push_audio(
                AudioEventKind::ChainHop,
                self.chain.max_hop_this_tick as f32,
                (fired_len as f32 / 24.0).clamp(0.3, 1.0),
            );
            self.camera_trauma = (self.camera_trauma + 0.14).min(0.85);
            if self.chain.current_chain_total >= 40 && self.chain.current_chain_total % 40 < fired_len as u32 {
                // High-chain reward: heal 1 shield pip (Kill Knight Wrath Blast inspiration!)
                if self.hp < self.max_hp {
                    self.hp += 1;
                }
                self.hitstop_ticks = self.hitstop_ticks.max(2); // ~33ms crisp freeze
                self.chroma_aberration = 0.75;
            }
        }
    }

    fn step_bullets(&mut self) {
        let mut i = 0;
        while i < self.bullets.len {
            if self.bullets.ttl[i] == 0 {
                self.bullets.swap_remove(i);
                continue;
            }
            self.bullets.ttl[i] -= 1;
            self.bullets.x[i] += self.bullets.vx[i] * FIXED_DT;
            self.bullets.y[i] += self.bullets.vy[i] * FIXED_DT;
            let bx = self.bullets.x[i];
            let by = self.bullets.y[i];
            if bx < -20.0 || bx > ARENA_W + 20.0 || by < -20.0 || by > ARENA_H + 20.0 {
                self.bullets.swap_remove(i);
                continue;
            }

            if self.bullets.team[i] == 0 {
                // Player projectile vs enemies via spatial hash
                let dmg = self.bullets.dmg[i];
                let br = self.bullets.radius[i];
                let mut hit_idx: Option<usize> = None;
                self.enemy_hash
                    .query_rect_for_radius(bx, by, br + 48.0, |eidx| {
                        if hit_idx.is_none() && eidx < self.enemies.len {
                            let dx = self.enemies.x[eidx] - bx;
                            let dy = self.enemies.y[eidx] - by;
                            let rr = br + self.enemies.radius[eidx];
                            if dx * dx + dy * dy <= rr * rr {
                                hit_idx = Some(eidx);
                            }
                        }
                    });
                if let Some(eidx) = hit_idx {
                    self.apply_enemy_damage(eidx, dmg, false);
                    if self.bullets.pierce[i] <= 1 {
                        self.bullets.swap_remove(i);
                        continue;
                    } else {
                        self.bullets.pierce[i] -= 1;
                    }
                }
            } else {
                // Enemy projectile vs Player Graze Ring & Forgiving Inner Core
                let dx = self.player_x - bx;
                let dy = self.player_y - by;
                let d2 = dx * dx + dy * dy;
                let hit_r = PLAYER_HITBOX_R + self.bullets.radius[i];
                if d2 <= hit_r * hit_r {
                    self.bullets.swap_remove(i);
                    self.damage_player();
                    continue;
                }
                let graze_r = PLAYER_GRAZE_R + self.bullets.radius[i];
                if self.bullets.grazed[i] == 0 && d2 <= graze_r * graze_r {
                    self.bullets.grazed[i] = 1;
                    self.graze_counter += 1;
                    self.snap_cooldown = self.snap_cooldown.saturating_sub(9); // -0.15s CD!
                    self.multiplier = (self.multiplier + 0.2).min(99.0);
                    self.push_audio(AudioEventKind::PlayerGraze, self.graze_counter as f32, 0.5);
                }
            }
            i += 1;
        }
    }

    fn step_enemies(&mut self) {
        // TODO(gpt)[WP-1]: Implement distinct AI states for HexOrbiter (kiting + 6-way rings),
        // BeamLancer (600ms telegraph beam + 950px/s dash), ShardSiphon (shard stealing & growth),
        // MidBossHexWeaver (3-anchor laser grid), and FinalBossMonolith (3-phase patterns).
        let mut i = 0;
        while i < self.enemies.len {
            if self.enemies.hp[i] <= 0.0 {
                self.kill_enemy(i);
                continue;
            }
            if self.enemies.hit_flash[i] > 0 {
                self.enemies.hit_flash[i] -= 1;
            }

            let kind = EnemyKind::from_u8(self.enemies.kind[i]);
            let dx = self.player_x - self.enemies.x[i];
            let dy = self.player_y - self.enemies.y[i];
            let dist = (dx * dx + dy * dy).sqrt().max(1.0);
            let speed = match kind {
                EnemyKind::SwarmDrifter => 135.0,
                EnemyKind::HexOrbiter => 95.0,
                EnemyKind::PrismSplitter => 78.0,
                EnemyKind::BeamLancer => 115.0,
                EnemyKind::ShardSiphon => 105.0,
                EnemyKind::MidBossHexWeaver => 65.0,
                EnemyKind::FinalBossMonolith => 52.0,
            };

            self.enemies.vx[i] = (dx / dist) * speed;
            self.enemies.vy[i] = (dy / dist) * speed;
            self.enemies.x[i] =
                (self.enemies.x[i] + self.enemies.vx[i] * FIXED_DT).clamp(16.0, ARENA_W - 16.0);
            self.enemies.y[i] =
                (self.enemies.y[i] + self.enemies.vy[i] * FIXED_DT).clamp(16.0, ARENA_H - 16.0);
            self.enemies.rot[i] = dy.atan2(dx);

            // Minimal firing loop for Orbiter & Bosses in vertical slice
            self.enemies.state_timer[i] += FIXED_DT;
            if matches!(
                kind,
                EnemyKind::HexOrbiter | EnemyKind::MidBossHexWeaver | EnemyKind::FinalBossMonolith
            ) && self.enemies.state_timer[i] >= 2.2
            {
                self.enemies.state_timer[i] = 0.0;
                let ring_n = if kind == EnemyKind::FinalBossMonolith { 12 } else { 6 };
                for k in 0..ring_n {
                    let a = (k as f32 / ring_n as f32) * core::f32::consts::TAU
                        + self.tick as f32 * 0.02;
                    self.bullets.spawn(
                        BulletTeam::Enemy,
                        3,
                        self.enemies.x[i],
                        self.enemies.y[i],
                        a.cos() * 195.0,
                        a.sin() * 195.0,
                        1.0,
                        4.5,
                        240,
                        1,
                    );
                }
            }

            // Player body contact check
            let hit_r = PLAYER_HITBOX_R + self.enemies.radius[i] * 0.85;
            if dist <= hit_r {
                self.damage_player();
            }

            i += 1;
        }
    }

    fn apply_enemy_damage(&mut self, idx: usize, raw_dmg: f32, is_chain: bool) {
        self.enemies.hit_flash[idx] = 3;
        if self.enemies.shield[idx] > 0.0 {
            // Final Boss Fracture Shield: 0.4x normal bullets, 3.0x Chain Detonation!
            let eff = if is_chain { raw_dmg * 3.0 } else { raw_dmg * 0.4 };
            self.enemies.shield[idx] = (self.enemies.shield[idx] - eff).max(0.0);
            if self.enemies.shield[idx] == 0.0 {
                self.push_audio(AudioEventKind::BossBreak, 1.0, 1.0);
                self.hitstop_ticks = self.hitstop_ticks.max(3);
                self.camera_trauma = 1.0;
            }
        } else {
            self.enemies.hp[idx] -= raw_dmg;
        }
    }

    fn kill_enemy(&mut self, idx: usize) {
        let ex = self.enemies.x[idx];
        let ey = self.enemies.y[idx];
        let kind = EnemyKind::from_u8(self.enemies.kind[idx]);
        let eaten = self.enemies.eaten_shards[idx];
        self.enemies.swap_remove(idx);

        let minutes = (self.tick as f32 * FIXED_DT) / 60.0;
        let base_xp = 1.5 + 0.46 * minutes;

        let drop_count = match kind {
            EnemyKind::SwarmDrifter => 1,
            EnemyKind::HexOrbiter => 2,
            EnemyKind::PrismSplitter => 5,
            EnemyKind::BeamLancer => 3,
            EnemyKind::ShardSiphon => 4 + ((eaten as usize * 3) / 2).min(24),
            EnemyKind::MidBossHexWeaver => 24,
            EnemyKind::FinalBossMonolith => 60,
        };

        for _ in 0..drop_count {
            let a = self.rng.range_f32(0.0, core::f32::consts::TAU);
            let s = self.rng.range_f32(30.0, 130.0);
            self.shards.spawn(ex, ey, a.cos() * s, a.sin() * s, base_xp);
        }

        // Splitter breaks into 3 fast Drifters!
        if kind == EnemyKind::PrismSplitter {
            for k in 0..3 {
                let a = (k as f32 / 3.0) * core::f32::consts::TAU;
                self.enemies.spawn(
                    EnemyKind::SwarmDrifter,
                    (ex + a.cos() * 18.0).clamp(16.0, ARENA_W - 16.0),
                    (ey + a.sin() * 18.0).clamp(16.0, ARENA_H - 16.0),
                    18.0 * (1.0 + 0.4 * minutes),
                    0.0,
                    10.0,
                );
            }
        }

        self.lattice.apply_explosive_force(ex, ey, 10.0, 90.0);
        self.push_audio(AudioEventKind::EnemyKill, 0.0, 0.4);

        if kind == EnemyKind::FinalBossMonolith && self.phase == GamePhase::Playing {
            self.phase = GamePhase::Victory;
            self.push_audio(AudioEventKind::BossBreak, 2.0, 1.0);
        }
    }

    fn damage_player(&mut self) {
        if self.player_iframes > 0 {
            return;
        }
        self.hp = self.hp.saturating_sub(1);
        self.player_iframes = 60; // 1.0s recovery i-frames
        self.multiplier = (self.multiplier * 0.5).max(1.0);
        self.hitstop_ticks = 4; // ~66ms hitstop
        self.camera_trauma = 0.9;
        self.chroma_aberration = 1.0;
        self.lattice
            .apply_explosive_force(self.player_x, self.player_y, 50.0, 260.0);
        self.push_audio(AudioEventKind::PlayerHurt, self.hp as f32, 1.0);
        if self.hp == 0 {
            self.phase = GamePhase::GameOver;
        }
    }

    fn grant_xp(&mut self, amount: f32) {
        self.xp += amount;
        if self.xp >= self.xp_next {
            self.xp -= self.xp_next;
            self.level += 1;
            self.xp_next = xp_for_level(self.level);
            self.upgrade_choices = self.loadout.roll_choices(&mut self.rng);
            self.phase = GamePhase::LevelUp;
            self.push_audio(AudioEventKind::LevelUp, self.level as f32, 1.0);
        }
    }

    fn find_nearest_enemy(&self, x: f32, y: f32, max_r: f32) -> Option<usize> {
        let mut best: Option<usize> = None;
        let mut best_d2 = max_r * max_r;
        self.enemy_hash.query_rect_for_radius(x, y, max_r, |i| {
            if i < self.enemies.len {
                let dx = self.enemies.x[i] - x;
                let dy = self.enemies.y[i] - y;
                let d2 = dx * dx + dy * dy;
                if d2 < best_d2 {
                    best_d2 = d2;
                    best = Some(i);
                }
            }
        });
        best
    }

    fn decay_postfx(&mut self) {
        self.camera_trauma = (self.camera_trauma - 2.2 * FIXED_DT).max(0.0);
        self.chroma_aberration = (self.chroma_aberration - 3.6 * FIXED_DT).max(0.0);
    }

    fn sync_hud(&mut self) {
        let shake = self.camera_trauma * self.camera_trauma * 16.0;
        let shake_ang = self.tick as f32 * 1.73;

        let mut boss_hp_frac = -1.0f32;
        let mut boss_shield_frac = -1.0f32;
        for i in 0..self.enemies.len {
            let k = EnemyKind::from_u8(self.enemies.kind[i]);
            if k == EnemyKind::MidBossHexWeaver || k == EnemyKind::FinalBossMonolith {
                boss_hp_frac = (self.enemies.hp[i] / self.enemies.max_hp[i].max(1.0)).clamp(0.0, 1.0);
                boss_shield_frac = if self.enemies.max_shield[i] > 0.0 {
                    (self.enemies.shield[i] / self.enemies.max_shield[i]).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                break;
            }
        }

        self.hud = HudSnapshot {
            tick: self.tick,
            phase: self.phase as u32,
            act: self.director.act,
            level: self.level,
            hp: self.hp,
            max_hp: self.max_hp,
            xp: self.xp,
            xp_next: self.xp_next,
            score: self.score,
            multiplier: self.multiplier,
            snap_cooldown_frac: self.snap_cooldown as f32 / PLAYER_SNAP_COOLDOWN as f32,
            active_chain_count: self.chain.current_chain_total,
            max_chain_record: self.chain.max_chain_record,
            armed_shard_count: self.hud.armed_shard_count,
            active_enemies: self.enemies.len as u32,
            active_shards: self.shards.len as u32,
            active_bullets: self.bullets.len as u32,
            active_particles: self.particles.active_count as u32,
            gpu_instance_count: self.gpu_instance_len as u32,
            camera_shake_x: shake_ang.cos() * shake,
            camera_shake_y: shake_ang.sin() * shake,
            chroma_aberration: self.chroma_aberration,
            hitstop_ticks: self.hitstop_ticks,
            boss_hp_frac,
            boss_shield_frac,
            lattice_max_strain: self.lattice.max_strain,
        };
    }

    /// Deterministic state digest for bit-for-bit replay regression tests.
    pub fn state_checksum(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mix = |acc: &mut u64, v: u64| {
            *acc ^= v;
            *acc = acc.wrapping_mul(0x1000_0000_01b3);
        };
        mix(&mut h, self.tick as u64);
        mix(&mut h, self.score as u64);
        mix(&mut h, self.level as u64);
        mix(&mut h, self.hp as u64);
        mix(&mut h, self.player_x.to_bits() as u64);
        mix(&mut h, self.player_y.to_bits() as u64);
        mix(&mut h, self.enemies.len as u64);
        mix(&mut h, self.shards.len as u64);
        mix(&mut h, self.chain.max_chain_record as u64);
        h
    }
}
