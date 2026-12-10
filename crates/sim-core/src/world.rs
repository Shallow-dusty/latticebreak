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
//! Milestone rules and acceptance tests are documented under `docs/tasks/`.

use core::f32::consts::{FRAC_PI_8, TAU};

use crate::arena_events::ArenaEvents;
use crate::bot::{choose_bot_upgrade, compute_bot_input, BotProfile};
use crate::builds::*;
use crate::chain::ChainEngine;
use crate::combat::*;
use crate::config::{
    xp_for_level, ARENA_H, ARENA_W, COL_DECAY_ASH, COL_DECAY_CYAN, COL_DECAY_GOLD, COL_SHARD_ARMED,
    FIXED_DT, MAX_AUDIO_EVENTS, MAX_ENEMIES, MAX_GPU_INSTANCES, MAX_SHARDS, PLAYER_HITBOX_R,
    PLAYER_MOVE_SPEED, PLAYER_SNAP_DIST, PLAYER_SNAP_IFRAMES, RUN_DURATION_TICKS,
};
use crate::director::WaveDirector;
use crate::entities::{
    BulletPool, BulletTeam, EnemyKind, EnemyPool, ParticleRing, ShardPool, ENEMY_MARGIN,
};
use crate::fracture::{FractureState, WELL_CENTER};
use crate::lattice::WarpingLattice;
use crate::protocol::{
    AudioEvent, AudioEventKind, GamePhase, GpuInstance, HudSnapshot, InputFrame, UpgradeChoice,
    INPUT_MANUAL_AIM, INPUT_SNAP,
};
use crate::render_pack::pack_world_instances;
use crate::rng::Rng;
use crate::spatial_hash::SpatialHash;
use crate::trails::Trail;

pub(crate) const ORBITER_CHARGE_TICKS: i32 = 33;
pub(crate) const CHARGE_WARNING_TICKS: i32 = 36;
const LANCER_DASH_TICKS: i32 = 27;
const LANCER_COOLDOWN_TICKS: i32 = 84;
const LANCER_DASH_SPEED: f32 = 950.0;
pub(crate) const LANCER_DASH_LENGTH: f32 = LANCER_DASH_SPEED * FIXED_DT * LANCER_DASH_TICKS as f32;
const SIPHON_RADIUS: f32 = 140.0;
const SIPHON_CONTACT: f32 = 18.0;
const SIPHON_CONSUMED: u32 = u32::MAX; // transient marker, compacted after all AI queries
const MONOLITH_WARNING_START: i32 = 72;
const MONOLITH_DASH_START: i32 = MONOLITH_WARNING_START + CHARGE_WARNING_TICKS;
const MONOLITH_DASH_TICKS: i32 = 24;
const MONOLITH_DASH_END: i32 = MONOLITH_DASH_START + MONOLITH_DASH_TICKS;
const MONOLITH_DASH_SPEED: f32 = 1050.0;
pub(crate) const MONOLITH_DASH_LENGTH: f32 =
    MONOLITH_DASH_SPEED * FIXED_DT * MONOLITH_DASH_TICKS as f32;

pub(crate) fn monolith_warning_ticks(timer: f32) -> Option<i32> {
    let ticks = (timer / FIXED_DT).round() as i32;
    (MONOLITH_WARNING_START..MONOLITH_DASH_START)
        .contains(&ticks)
        .then_some(ticks - MONOLITH_WARNING_START)
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RunMode {
    #[default]
    Arcade = 0,
    ZeroGun = 1,
}

fn reflect_inside(v: f32, max: f32) -> f32 {
    (if v < 0.0 { -v } else if v > max { 2.0 * max - v } else { v }).clamp(0.0, max)
}

pub struct World {
    pub run_mode: RunMode,
    pub pull_energy: f32,
    pub(crate) fracture: FractureState,
    pub seed: u64,
    pub tick: u32,
    pub phase: GamePhase,
    pub bot_profile: BotProfile,
    bot_command: InputFrame,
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
    pub(crate) weapon_cooldowns: [f32; 4],
    pub(crate) orbit_angle: f32,
    pub(crate) stored_shards: u8,
    pub(crate) bullet_time: u8,
    pub(crate) graze_charge: u32,
    pub(crate) levelup_resume: GamePhase,
    pub graze_counter: u32,

    // Juice / feel state
    pub hitstop_ticks: u32,
    pub camera_trauma: f32,
    pub chroma_aberration: f32,

    // Subsystems (all pre-allocated -> zero runtime heap growth)
    pub loadout: Loadout,
    pub director: WaveDirector,
    pub(crate) arena_events: ArenaEvents,
    pub(crate) bounty_upgrades: u8,
    pub(crate) trail: Trail,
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
            run_mode: RunMode::Arcade,
            pull_energy: 1.0,
            fracture: FractureState::default(),
            seed,
            tick: 0,
            phase: GamePhase::Playing,
            bot_profile: BotProfile::Off,
            bot_command: InputFrame::default(),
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
            weapon_cooldowns: [0.0; 4],
            orbit_angle: 0.0,
            stored_shards: 0,
            bullet_time: 0,
            graze_charge: 0,
            levelup_resume: GamePhase::Playing,
            graze_counter: 0,
            hitstop_ticks: 0,
            camera_trauma: 0.0,
            chroma_aberration: 0.0,
            loadout: Loadout::new(chassis),
            director: WaveDirector::new(),
            arena_events: ArenaEvents::new(RunMode::Arcade),
            bounty_upgrades: 0,
            trail: Trail::default(),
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
        self.run_mode = RunMode::Arcade;
        self.fracture = FractureState { time_scale: 1.0, ..FractureState::default() };
        self.pull_energy = 1.0;
        self.upgrade_choices.fill(UpgradeChoice::default());
        self.seed = seed;
        self.tick = 0;
        self.phase = GamePhase::Playing;
        self.bot_command = InputFrame::default();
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
        self.weapon_cooldowns = [0.0; 4];
        self.orbit_angle = 0.0;
        self.stored_shards = 0;
        self.bullet_time = 0;
        self.graze_charge = 0;
        self.levelup_resume = GamePhase::Playing;
        self.graze_counter = 0;
        self.hitstop_ticks = 0;
        self.camera_trauma = 0.0;
        self.chroma_aberration = 0.0;

        self.director.reset();
        self.arena_events = ArenaEvents::new(self.run_mode);
        self.bounty_upgrades = 0;
        self.trail = Trail::default();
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

    /// Select a ruleset after reset, before advancing the run.
    pub fn set_run_mode(&mut self, mode: RunMode) {
        if self.tick != 0 {
            return;
        }
        self.run_mode = mode;
        self.loadout = Loadout::new(self.loadout.chassis);
        if mode == RunMode::ZeroGun {
            self.loadout.weapon_ranks.fill(0);
        }
        self.arena_events = ArenaEvents::new(mode);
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
        } else if matches!(
            kind,
            AudioEventKind::GateShattered | AudioEventKind::BountyHarvested | AudioEventKind::LatticePull
        ) {
            self.audio_events[MAX_AUDIO_EVENTS - 1] = AudioEvent {
                kind: kind as u32,
                param0,
                param1,
            };
        }
    }

    pub(crate) fn arena_pan(x: f32) -> f32 {
        (2.0 * x / ARENA_W - 1.0).clamp(-1.0, 1.0)
    }

    pub fn choose_upgrade(&mut self, slot: u32) {
        if self.phase != GamePhase::LevelUp {
            return;
        }
        let Some(choice) = self.upgrade_choices.get(slot as usize).copied() else {
            return;
        };
        let contract = self.upgrade_choices[0].kind == 3;
        if contract {
            if choice.kind != 3 || choice.item_id == 0 {
                return;
            }
            self.debug_set_contract(choice.item_id);
        } else if choice.item_id != 0 {
            self.loadout.apply_upgrade(choice.item_id);
        }
        self.phase = self.levelup_resume;
        if self.bounty_upgrades > 0 {
            self.bounty_upgrades -= 1;
            self.grant_xp(self.xp_next);
        } else if contract {
            self.grant_xp(0.0);
        }
        self.sync_hud();
    }

    /// Headless runners can skip decorative physics without changing combat or RNG draws.
    pub fn disable_visuals(&mut self) {
        self.lattice.enabled = false;
        self.particles.enabled = false;
        self.chain.record_visuals = false;
    }

    pub fn enter_endless(&mut self) {
        if self.phase == GamePhase::Victory {
            self.phase = GamePhase::Endless;
            self.director.act = 5;
            self.sync_hud();
        }
    }

    pub fn debug_jump_wave(&mut self, act: u32) {
        let new_tick = self.director.jump_to_act(act);
        self.tick = new_tick;
        self.arena_events.jump(new_tick, self.run_mode);
        self.fracture.volley_clock = (new_tick % 30) as f32;
        self.trail = Trail::default();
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
            let choices = self.loadout.roll_choices_for_mode(&mut self.rng, self.run_mode == RunMode::ZeroGun);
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
            // Balanced reacts on a coarser cadence than Skilled. A Snap press is one-shot.
            let cadence = if self.bot_profile == BotProfile::Balanced {
                21
            } else {
                1
            };
            if self.tick % cadence == 0 {
                self.bot_command = compute_bot_input(self, self.bot_profile);
            }
            let command = self.bot_command;
            self.bot_command.flags &= !INPUT_SNAP;
            command
        } else {
            external_input
        };

        self.tick += 1;
        self.bullet_time = self.bullet_time.saturating_sub(1);
        if self.snap_cooldown > 0 {
            self.snap_cooldown -= 1;
        }
        if self.player_iframes > 0 {
            self.player_iframes -= 1;
        }

        // 1. Spawn scheduled waves before indexing; keep enemy indices stable through AI steering.
        let previous_act = self.director.act;
        self.director.step(
            self.tick,
            self.phase == GamePhase::Endless,
            // Physics kills arrive in bursts; leave breathing room between packs without guns.
            if self.run_mode == RunMode::ZeroGun { 0.60 } else { 1.0 },
            &mut self.enemies,
            &mut self.rng,
        );
        if self.director.act != previous_act && matches!(self.director.act, 2..=4) {
            self.offer_contract();
        }
        self.opening_calibration();
        self.spawn_drifting_cluster();
        self.enemy_hash
            .rebuild(&self.enemies.x, &self.enemies.y, self.enemies.len);
        self.shard_hash
            .rebuild(&self.shards.x, &self.shards.y, self.shards.len);

        // 2. Player movement & Phase-Snap Dash
        let from = (self.player_x, self.player_y);
        self.spawn_arena_events();
        let snap_from = self.step_player(input);
        self.cross_gates(from, snap_from);
        self.step_fracture(input);
        if pack_render {
            self.trail.record(
                self.tick,
                from,
                (self.player_x, self.player_y),
                self.player_aim_angle,
            );
        }

        // 3. Weapons and active resonance effects
        self.step_weapons();

        // 4. Shards physics, Orbit Absorb vs Armed highlight, and 2-Tick Chain Detonation wavefront
        self.step_shards_and_chains();
        if !self.chain.fired_this_tick.is_empty() {
            self.shard_hash
                .rebuild(&self.shards.x, &self.shards.y, self.shards.len);
        }

        // 5. Bullets movement, enemy hit detection, player graze & hurt checks
        self.step_bullets();
        self.settle_bounty();

        // 6. Enemies AI movement, player contact damage, Boss victory detection
        self.step_enemies();
        if self.tick >= RUN_DURATION_TICKS
            && (self.phase == GamePhase::Playing
                || (self.phase == GamePhase::LevelUp && self.levelup_resume == GamePhase::Playing))
        {
            self.phase = GamePhase::GameOver;
        }

        // 7. Elastic Warping Lattice & Visual Particles
        self.lattice.step();
        self.particles.step(FIXED_DT);
        self.decay_postfx();

        // 8. Update HUD snapshot & optionally pack GPU buffers
        self.sync_hud();
        if pack_render {
            self.lattice.pack_gpu_lines();
            pack_world_instances(self);
        }
    }

    fn opening_calibration(&mut self) {
        match self.tick {
            12 => {
                let (x, y) = (self.player_x, self.player_y);
                self.lattice.apply_explosive_force(x, y, 26.0, 280.0);
                self.particles
                    .emit(x, y, 0.0, 0.0, 48.0, 0.62, 0.0, COL_DECAY_CYAN, 7);
            }
            90 | 300 => {
                // Spawn inward on one side of the player. Aim down the long axis of
                // the arena so the full formation stays visible even from a corner.
                let side = if self.player_x <= ARENA_W * 0.5 {
                    1.0
                } else {
                    -1.0
                };
                let y = self.player_y.clamp(96.0, ARENA_H - 96.0);
                for (dx, dy) in [
                    (-26.0, 0.0),
                    (-9.0, -24.0),
                    (-9.0, 24.0),
                    (10.0, -39.0),
                    (10.0, 39.0),
                    (26.0, -15.0),
                    (26.0, 15.0),
                ] {
                    self.enemies.spawn(
                        EnemyKind::SwarmDrifter,
                        self.player_x + side * (296.0 + dx),
                        y + dy,
                        8.0,
                        0.0,
                        11.0,
                    );
                }
            }
            _ => {}
        }
    }

    fn step_player(&mut self, input: InputFrame) -> Option<(f32, f32)> {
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
        } else if let Some(b) = self.arena_events.bounty {
            self.player_aim_angle = (b.y - self.player_y).atan2(b.x - self.player_x);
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
            self.fracture.last_snap = self.tick;
            self.fracture.snap_chain = 0;
            self.snap_cooldown = self.loadout.snap_cooldown_ticks();

            // Ignite volatile shards at both midpoint and arrival point!
            let snap_r = self.loadout.snap_radius();
            let mid_x = 0.5 * (prev_x + self.player_x);
            let mid_y = 0.5 * (prev_y + self.player_y);
            self.release_event_horizon(dir_y.atan2(dir_x));
            if self.loadout.rank_of(MOD_VORTEX_WAKE) > 0 {
                self.vortex_wake(mid_x, mid_y);
            }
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

            if self.particles.enabled {
                self.trail.snap(
                    self.tick,
                    (prev_x, prev_y),
                    (self.player_x, self.player_y),
                    dir_y.atan2(dir_x),
                    ignited > 0,
                );
            }

            // Cooldown refund on big cluster snap (>=25 shards -> 45% refund!)
            if ignited >= 25 {
                self.snap_cooldown = (self.snap_cooldown as f32 * 0.55) as u32;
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
            self.push_audio(
                AudioEventKind::PhaseSnap,
                ignited as f32,
                Self::arena_pan(mid_x),
            );
            return Some((prev_x, prev_y));
        }
        None
    }

    fn step_shards_and_chains(&mut self) {
        let snap_r = self.loadout.snap_radius();
        let snap_r2 = snap_r * snap_r;
        let absorb_r2 = self.loadout.absorb_radius().powi(2);
        let tether_r = self.loadout.tether_radius();
        let mut armed_count = 0u32;
        let glass = self.has_contract(CONTRACT_GLASS);
        let well = self.has_contract(CONTRACT_WELL);
        let (pull_radius, pull_force) = self.pull_tuning();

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
            self.steer_shard(i, well, pull_radius, pull_force);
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
            if !glass && d2 < absorb_r2 {
                let d = d2.sqrt().max(1.0);
                if d < 18.0 {
                    let xp_val = self.shards.xp_value[i];
                    self.shards.swap_remove(i);
                    self.grant_xp(xp_val);
                    self.add_overclock(0.05);
                    if self.loadout.has_evolution(EVO_EVENT_HORIZON) {
                        self.stored_shards = self.stored_shards.saturating_add(1).min(24);
                    }
                    self.add_score(10.0 * self.multiplier);
                    self.push_audio(AudioEventKind::ShardAbsorb, self.multiplier, 0.3);
                    continue;
                } else {
                    let pull = 280.0;
                    self.shards.vx[i] += (dx / d) * pull * FIXED_DT * 6.0;
                    self.shards.vy[i] += (dy / d) * pull * FIXED_DT * 6.0;
                }
            }

            if tether_r > 0.0 && d2 < tether_r * tether_r {
                let d = d2.sqrt().max(1.0);
                let pull = 24.0 * (1.0 / d - 1.0 / tether_r);
                self.shards.vx[i] += dx * pull;
                self.shards.vy[i] += dy * pull;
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
        let hop_r = self.chain_hop_radius();
        self.chain
            .step(self.tick, hop_r, &mut self.shards, &self.shard_hash);

        if !self.chain.fired_this_tick.is_empty() {
            let fired_len = self.chain.fired_this_tick.len();
            let base_chain_dmg = self.loadout.chain_damage(self.level, self.multiplier);
            let blast_r = hop_r * 1.05;
            let blast_r2 = blast_r * blast_r;
            if glass {
                let count = self.chain.current_chain_total;
                let milestones = count / 10 - (count - fired_len as u32) / 10;
                if milestones > 0 {
                    self.charge_graze_shield(6 * milestones);
                }
            }

            // Process each detonated shard (capped strictly at 64/tick!)
            for ev_idx in 0..fired_len {
                let ev = self.chain.fired_this_tick[ev_idx];
                // A long wave preserves its reach and rewards, but the distant tail loses impact.
                let chain_damage = base_chain_dmg / (1.0 + 0.14 * ev.hop as f32);
                // Chain detonated shards still award 125% Hyper-XP + score!
                if !glass || ev.snap_origin != 0 {
                    self.grant_xp(ev.xp_value * 1.25 * if glass { 1.75 } else { 1.0 });
                }
                self.add_overclock(0.14);
                self.add_score(25.0 * self.multiplier * (1.0 + ev.hop as f32 * 0.15));

                if self.loadout.chassis == ChassisId::GlassEdge
                    && ev.snap_origin != 0 && ev.snap_origin == self.fracture.last_snap
                    && self.fracture.snap_chain < 4
                {
                    self.fracture.snap_chain += 1;
                    if self.fracture.snap_chain == 4 {
                        self.snap_cooldown = 0;
                    }
                }

                if fired_len >= 10 && ev_idx == 0 && self.loadout.rank_of(MOD_IMPLOSION_CORE) > 0 {
                    self.pull_enemies(ev.x, ev.y, 180.0, 170.0);
                }
                // AoE damage to enemies (3x multiplier against Boss fracture shields!)
                let mut boss_broke = false;
                let enemies = &mut self.enemies;
                self.enemy_hash
                    .query_rect_for_radius(ev.x, ev.y, blast_r, |eidx| {
                        if eidx < enemies.len {
                            let dx = enemies.x[eidx] - ev.x;
                            let dy = enemies.y[eidx] - ev.y;
                            if dx * dx + dy * dy <= blast_r2 {
                                boss_broke |= Self::hit_enemy(enemies, eidx, chain_damage, true);
                            }
                        }
                    });
                if boss_broke {
                    self.on_boss_shield_break();
                }

                if self.loadout.has_evolution(EVO_TESLA_LATTICE) {
                    self.tesla_lattice(ev.x, ev.y, chain_damage * 0.38);
                }
                self.hit_bounty(ev.x, ev.y, blast_r, chain_damage, true);
                // Bullet-cancel enemy projectiles inside detonation wavefront!
                let mut bi = 0;
                while bi < self.bullets.len {
                    if self.bullets.team[bi] == 1 {
                        let dx = self.bullets.x[bi] - ev.x;
                        let dy = self.bullets.y[bi] - ev.y;
                        if dx * dx + dy * dy <= blast_r2 {
                            self.bullets.swap_remove(bi);
                            self.add_score(50.0);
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

            if self.loadout.has_evolution(EVO_BULLET_TIME_RIPPLE)
                && self.chain.current_chain_total >= 30
                && self.chain.current_chain_total - (fired_len as u32) < 30
            {
                self.bullet_time = 42;
            }

            // Trigger pentatonic harmonic chain hop sound & budgeted juice (hitstop + trauma)
            let chain_center = self
                .chain
                .fired_this_tick
                .iter()
                .map(|ev| ev.x)
                .sum::<f32>()
                / fired_len as f32;
            let hop_and_energy = self.chain.max_hop_this_tick as f32
                + 0.5 * (fired_len as f32 / 24.0).clamp(0.3, 1.0);
            self.push_audio(
                AudioEventKind::ChainHop,
                hop_and_energy,
                Self::arena_pan(chain_center),
            );
            self.camera_trauma = (self.camera_trauma + 0.14).min(0.85);
            if self.chain.current_chain_total >= 40
                && self.chain.current_chain_total - (fired_len as u32) < 40
            {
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
        let chrono = if self.chain.current_chain_total > 0 {
            self.loadout.rank_of(MOD_CHRONO_FRACTURE)
        } else {
            0
        };
        let ricochet = self.loadout.has_evolution(EVO_RICOCHET_STORM);
        let mirror = self.has_contract(CONTRACT_MIRROR);
        let well = self.has_contract(CONTRACT_WELL);
        let (pull_radius, pull_force) = self.pull_tuning();
        while i < self.bullets.len {
            let kind = self.bullets.kind[i];
            if self.bullets.ttl[i] == 0 {
                if matches!(kind, MORTAR | SINGULARITY) && !self.mortar_impact(i) {
                    i += 1;
                } else {
                    self.bullets.swap_remove(i);
                }
                continue;
            }
            self.bullets.ttl[i] -= 1;
            if kind == SINGULARITY {
                if self.bullets.ttl[i] == 0 {
                    self.mortar_impact(i);
                    self.bullets.swap_remove(i);
                    continue;
                }
                if self.bullets.ttl[i] % 6 == 0 {
                    self.pull_enemies(self.bullets.x[i], self.bullets.y[i], 185.0, 240.0);
                }
                i += 1;
                continue;
            }
            let friendly = self.bullets.team[i] == 0;
            let slow = if friendly {
                1.0
            } else if self.bullet_time > 0 {
                0.35
            } else if chrono > 0
                && (self.bullets.x[i] - self.player_x).powi(2)
                    + (self.bullets.y[i] - self.player_y).powi(2)
                    <= 67600.0
            {
                (1.0 - 0.15 * chrono as f32).max(0.35)
            } else {
                1.0
            };
            let slow = if friendly { slow } else {
                let scale = self.fracture.time_scale;
                if self.fracture.pull_hold_ticks > 0 {
                    self.bend_bullet(i, self.fracture.pull_anchor, 220.0 * pull_radius / 250.0, 0.16 * pull_force * scale);
                }
                if well {
                    self.bend_bullet(i, WELL_CENTER, 225.0, 0.035 * scale);
                }
                slow * scale
            };
            self.bullets.x[i] += self.bullets.vx[i] * FIXED_DT * slow;
            self.bullets.y[i] += self.bullets.vy[i] * FIXED_DT * slow;
            let mut bx = self.bullets.x[i];
            let mut by = self.bullets.y[i];
            let wall_x = !(0.0..=ARENA_W).contains(&bx);
            let wall_y = !(0.0..=ARENA_H).contains(&by);
            if (friendly || mirror) && (wall_x || wall_y) && self.bullets.rebounds[i] > 0 {
                self.bullets.rebounds[i] -= 1;
                if friendly && mirror {
                    self.bullets.dmg[i] *= 1.25;
                }
                let boost = if kind == FLAK && ricochet { 1.4 } else { 1.0 };
                self.bullets.vx[i] *= if wall_x { -boost } else { boost };
                self.bullets.vy[i] *= if wall_y { -boost } else { boost };
                bx = if mirror { reflect_inside(bx, ARENA_W) } else { bx.clamp(0.0, ARENA_W) };
                by = if mirror { reflect_inside(by, ARENA_H) } else { by.clamp(0.0, ARENA_H) };
                self.bullets.x[i] = bx;
                self.bullets.y[i] = by;
            } else if bx < -20.0 || bx > ARENA_W + 20.0 || by < -20.0 || by > ARENA_H + 20.0 {
                if kind == MORTAR {
                    self.bullets.x[i] = bx.clamp(0.0, ARENA_W);
                    self.bullets.y[i] = by.clamp(0.0, ARENA_H);
                    if !self.mortar_impact(i) {
                        i += 1;
                        continue;
                    }
                }
                self.bullets.swap_remove(i);
                continue;
            }

            let br = self.bullets.radius[i];
            if friendly {
                if kind == FLAK && ricochet {
                    if let Some(j) = (0..self.bullets.len).find(|&j| {
                        self.bullets.team[j] == 1
                            && self.bullets.ttl[j] > 0
                            && (self.bullets.x[j] - bx).powi(2) + (self.bullets.y[j] - by).powi(2)
                                <= (br + self.bullets.radius[j]).powi(2)
                    }) {
                        self.bullets.ttl[j] = 0;
                        self.bullets.swap_remove(i);
                        continue;
                    }
                }
                let mut hit_idx = None;
                self.enemy_hash
                    .query_rect_for_radius(bx, by, br + 46.0, |j| {
                        if hit_idx.is_none() && self.enemies.hp[j] > 0.0 {
                            let dx = self.enemies.x[j] - bx;
                            let dy = self.enemies.y[j] - by;
                            let r = br + self.enemies.radius[j];
                            if dx * dx + dy * dy <= r * r {
                                hit_idx = Some(j);
                            }
                        }
                    });
                let bounty_contact = hit_idx.is_none()
                    && self.hit_bounty(
                        bx,
                        by,
                        br,
                        if kind == MORTAR {
                            0.0
                        } else {
                            self.bullets.dmg[i]
                        },
                        false,
                    );
                if kind == MORTAR {
                    if (hit_idx.is_some() || bounty_contact || self.refract(i))
                        && self.mortar_impact(i)
                    {
                        self.bullets.swap_remove(i);
                        continue;
                    }
                } else if let Some(j) = hit_idx {
                    self.combat_hit(j, self.bullets.dmg[i], false);
                    if kind == FLAK && !matches!(self.enemies.kind[j], 3 | 5 | 6) {
                        self.enemies.kx[j] += self.bullets.vx[i] * 0.25;
                        self.enemies.ky[j] += self.bullets.vy[i] * 0.25;
                    }
                    if self.bullets.pierce[i] <= 1 {
                        self.bullets.swap_remove(i);
                        continue;
                    }
                    self.bullets.pierce[i] -= 1;
                } else if bounty_contact || self.refract(i) {
                    self.bullets.swap_remove(i);
                    continue;
                }
            } else {
                let dx = self.player_x - bx;
                let dy = self.player_y - by;
                let d2 = dx * dx + dy * dy;
                if self.event_horizon_blocks(bx, by, br, d2) {
                    self.bullets.swap_remove(i);
                    continue;
                }
                let hit_r = PLAYER_HITBOX_R + br;
                if d2 <= hit_r * hit_r {
                    self.bullets.swap_remove(i);
                    self.damage_player();
                    continue;
                }
                let graze_r = self.loadout.graze_radius() + br;
                if self.bullets.grazed[i] == 0 && d2 <= graze_r * graze_r {
                    self.bullets.grazed[i] = 1;
                    self.graze_counter += 1;
                    self.snap_cooldown = self.snap_cooldown.saturating_sub(9);
                    self.add_overclock(0.2);
                    self.charge_graze_shield(1);
                    self.push_audio(AudioEventKind::PlayerGraze, self.graze_counter as f32, 0.5);
                }
            }
            i += 1;
        }
    }

    fn charge_graze_shield(&mut self, charge: u32) {
        let aegis = u32::from(self.loadout.rank_of(MOD_MIRROR_AEGIS));
        let evolved = self.loadout.has_evolution(EVO_AEGIS_NOVA);
        let goal = if evolved { 20 } else { 30 - 3 * aegis };
        if aegis > 0 || evolved || self.has_contract(CONTRACT_GLASS) {
            let total = self.graze_charge + charge;
            self.hp = (self.hp + total / goal).min(self.max_hp);
            self.graze_charge = total % goal;
        }
    }

    fn step_enemies(&mut self) {
        // Steering reads a stable enemy hash; movement and swap-removal happen after all queries.
        let count = self.enemies.len;
        let mut stolen_shards = false;
        let (pull_radius, pull_force) = self.pull_tuning();
        let volley_step = if self.has_contract(CONTRACT_TIME) && self.fracture.moving { 1.15 } else { 1.0 };
        self.fracture.volley_clock += volley_step;
        let spiral_volley = self.fracture.volley_clock >= 30.0;
        if spiral_volley {
            self.fracture.volley_clock -= 30.0;
        }

        for i in 0..count {
            if self.enemies.hp[i] <= 0.0 {
                continue;
            }
            self.enemies.hit_flash[i] = self.enemies.hit_flash[i].saturating_sub(1);
            let dx = self.player_x - self.enemies.x[i];
            let dy = self.player_y - self.enemies.y[i];
            let dist = (dx * dx + dy * dy).sqrt();
            let inv_dist = 1.0 / dist.max(1.0);
            let toward = (dx * inv_dist, dy * inv_dist);

            let kind = EnemyKind::from_u8(self.enemies.kind[i]);
            let (mut vx, mut vy) = match kind {
                EnemyKind::SwarmDrifter => self.drifter_velocity(i, toward),
                EnemyKind::HexOrbiter => self.step_orbiter(i, dist, dy.atan2(dx)),
                EnemyKind::PrismSplitter => (toward.0 * 78.0, toward.1 * 78.0),
                EnemyKind::BeamLancer => self.step_lancer(i, dist, toward),
                EnemyKind::ShardSiphon => self.step_siphon(i, toward, &mut stolen_shards),
                EnemyKind::MidBossHexWeaver => self.step_hex_weaver(i, toward),
                EnemyKind::FinalBossMonolith => self.step_monolith(i, toward, spiral_volley),
            };
            if self.fracture.pull_hold_ticks > 0 && matches!(kind, EnemyKind::SwarmDrifter | EnemyKind::HexOrbiter | EnemyKind::PrismSplitter) {
                let (ax, ay) = self.fracture.pull_anchor;
                let (dx, dy) = (ax - self.enemies.x[i], ay - self.enemies.y[i]);
                let d = dx.hypot(dy);
                if d < pull_radius {
                    let gain = 115.0 * pull_force * (1.0 - d / pull_radius) / d.max(40.0);
                    vx += dx * gain;
                    vy += dy * gain;
                }
            }
            self.enemies.vx[i] = vx * self.fracture.time_scale;
            self.enemies.vy[i] = vy * self.fracture.time_scale;
            if vx != 0.0 || vy != 0.0 {
                self.enemies.rot[i] = vy.atan2(vx);
            }
        }

        if stolen_shards {
            let mut i = 0;
            while i < self.shards.len {
                if self.shards.ttl[i] == SIPHON_CONSUMED {
                    self.shards.swap_remove(i);
                } else {
                    i += 1;
                }
            }
        }

        for i in 0..count {
            if self.enemies.hp[i] <= 0.0 {
                continue;
            }
            let vx = self.enemies.vx[i] + self.enemies.kx[i] * self.fracture.time_scale;
            let vy = self.enemies.vy[i] + self.enemies.ky[i] * self.fracture.time_scale;
            self.enemies.kx[i] *= 0.82;
            self.enemies.ky[i] *= 0.82;
            let x = self.enemies.x[i] + vx * FIXED_DT;
            let y = self.enemies.y[i] + vy * FIXED_DT;
            let kind = EnemyKind::from_u8(self.enemies.kind[i]);
            let (min_x, max_x, min_y, max_y) = kind.movement_bounds();
            self.enemies.x[i] = x.clamp(min_x, max_x);
            self.enemies.y[i] = y.clamp(min_y, max_y);
            let hit_wall = (vx < 0.0 && x <= min_x)
                || (vx > 0.0 && x >= max_x)
                || (vy < 0.0 && y <= min_y)
                || (vy > 0.0 && y >= max_y);
            if hit_wall {
                if kind == EnemyKind::BeamLancer && self.enemies.ai_state[i] == 2 {
                    self.end_lancer_dash(i);
                } else if kind == EnemyKind::FinalBossMonolith
                    && self.enemies.ai_state[i] == 3
                    && self.enemies.state_timer[i] >= MONOLITH_DASH_START as f32 * FIXED_DT
                {
                    self.set_enemy_timer(i, 0);
                }
            }

            let dx = self.player_x - self.enemies.x[i];
            let dy = self.player_y - self.enemies.y[i];
            let hit_r = PLAYER_HITBOX_R + self.enemies.radius[i] * 0.85;
            if dx * dx + dy * dy <= hit_r * hit_r {
                self.damage_player();
            }
        }

        let mut i = 0;
        while i < self.enemies.len {
            if self.enemies.hp[i] <= 0.0 {
                self.kill_enemy(i);
            } else {
                i += 1;
            }
        }
    }

    fn drifter_velocity(&self, i: usize, toward: (f32, f32)) -> (f32, f32) {
        const SEPARATION: f32 = 22.0;
        let x = self.enemies.x[i];
        let y = self.enemies.y[i];
        let (mut sx, mut sy, mut n) = (0.0, 0.0, 0_u32);
        self.enemy_hash
            .query_rect_for_radius(x, y, SEPARATION, |j| {
                if i == j
                    || self.enemies.kind[j] != EnemyKind::SwarmDrifter as u8
                    || self.enemies.hp[j] <= 0.0
                {
                    return;
                }
                let dx = x - self.enemies.x[j];
                let dy = y - self.enemies.y[j];
                let d2 = dx * dx + dy * dy;
                if d2 < SEPARATION * SEPARATION {
                    if d2 <= 1e-6 {
                        // Opposite pushes for coincident pairs; no random draw or division by zero.
                        let sign = if i < j { -1.0 } else { 1.0 };
                        if (i ^ j) & 1 == 0 {
                            sx += sign;
                        } else {
                            sy += sign;
                        }
                    } else {
                        let d = d2.sqrt();
                        let weight = 1.0 / d - 1.0 / SEPARATION;
                        sx += dx * weight;
                        sy += dy * weight;
                    }
                    n += 1;
                }
            });
        let separation_speed = 90.0 / n.max(1) as f32;
        (
            toward.0 * 135.0 + sx * separation_speed,
            toward.1 * 135.0 + sy * separation_speed,
        )
    }

    // Keep the existing timer in seconds for rendering, but advance in integral ticks so
    // float accumulation cannot shorten a warning or add a frame to a dash.
    fn advance_enemy_timer(&mut self, i: usize) -> i32 {
        let ticks = (self.enemies.state_timer[i] / FIXED_DT).round() as i32 + 1;
        self.set_enemy_timer(i, ticks);
        ticks
    }

    fn set_enemy_timer(&mut self, i: usize, ticks: i32) {
        self.enemies.state_timer[i] = ticks as f32 * FIXED_DT;
    }

    fn step_orbiter(&mut self, i: usize, dist: f32, aim: f32) -> (f32, f32) {
        let elapsed = self.advance_enemy_timer(i);
        if self.enemies.ai_state[i] == 0 && elapsed >= self.enemy_fire_period(99 + ORBITER_CHARGE_TICKS) - ORBITER_CHARGE_TICKS {
            self.enemies.ai_state[i] = 1;
            self.set_enemy_timer(i, 0);
        } else if self.enemies.ai_state[i] == 1 && elapsed >= ORBITER_CHARGE_TICKS {
            self.enemy_ring(i, 6, aim, 145.0);
            self.enemies.ai_state[i] = 0;
            self.set_enemy_timer(i, 0);
        }

        let radial = if dist < 260.0 {
            -95.0
        } else if dist > 340.0 {
            95.0
        } else {
            0.0
        };
        let (sin, cos) = aim.sin_cos();
        (cos * radial - sin * 85.0, sin * radial + cos * 85.0)
    }

    fn step_lancer(&mut self, i: usize, dist: f32, toward: (f32, f32)) -> (f32, f32) {
        let elapsed = self.advance_enemy_timer(i);
        if self.enemies.ai_state[i] == 1 {
            if elapsed < CHARGE_WARNING_TICKS {
                return (0.0, 0.0);
            }
            self.enemies.ai_state[i] = 2;
            self.set_enemy_timer(i, 0);
        } else if self.enemies.ai_state[i] == 2 && elapsed >= LANCER_DASH_TICKS {
            self.end_lancer_dash(i);
        }

        if self.enemies.ai_state[i] == 2 {
            let angle = self.enemies.aux_angle[i];
            let (sin, cos) = angle.sin_cos();
            if elapsed % 2 == 0 {
                self.particles.emit(
                    self.enemies.x[i],
                    self.enemies.y[i],
                    -cos * 65.0,
                    -sin * 65.0,
                    4.5,
                    0.20,
                    angle,
                    COL_DECAY_ASH,
                    1,
                );
            }
            return (cos * LANCER_DASH_SPEED, sin * LANCER_DASH_SPEED);
        }

        if self.enemies.state_timer[i] >= 0.0 && dist <= 480.0 {
            let aim = toward.1.atan2(toward.0);
            self.enemies.ai_state[i] = 1;
            self.enemies.aux_angle[i] = aim;
            self.enemies.rot[i] = aim;
            self.set_enemy_timer(i, 0);
            return (0.0, 0.0);
        }
        if self.enemies.state_timer[i] > 0.0 {
            self.set_enemy_timer(i, 0);
        }
        (toward.0 * 115.0, toward.1 * 115.0)
    }

    fn end_lancer_dash(&mut self, i: usize) {
        self.enemies.ai_state[i] = 0;
        self.set_enemy_timer(i, -LANCER_COOLDOWN_TICKS);
    }

    fn step_siphon(&mut self, i: usize, toward: (f32, f32), stolen: &mut bool) -> (f32, f32) {
        let x = self.enemies.x[i];
        let y = self.enemies.y[i];
        let mut nearest = None;
        let mut eaten = 0u16;
        let mut vortex_active = false;
        let mut search_radius = SIPHON_RADIUS;
        // 2240 px reaches the far corner even from the opposite corner (diagonal ≈2203 px).
        const MAX_SEARCH_RADIUS: f32 = SIPHON_RADIUS * 16.0;
        let shards = &mut self.shards;

        // Grow the query only when no eligible shard is nearby. The first non-empty circle
        // contains the true nearest shard; no need to scan the whole arena in the common case.
        while shards.len > 0 {
            let mut best_d2 = search_radius * search_radius;
            self.shard_hash
                .query_rect_for_radius(x, y, search_radius, |j| {
                    if shards.state[j] == 2
                        || shards.ttl[j] == SIPHON_CONSUMED
                        || shards.ttl[j] == 0
                    {
                        return;
                    }
                    let dx = shards.x[j] - x;
                    let dy = shards.y[j] - y;
                    let d2 = dx * dx + dy * dy;
                    if search_radius == SIPHON_RADIUS && d2 <= SIPHON_RADIUS * SIPHON_RADIUS {
                        vortex_active = true;
                        if d2 < SIPHON_CONTACT * SIPHON_CONTACT {
                            // Defer swap_remove so later siphons never query stale bucket indices.
                            shards.ttl[j] = SIPHON_CONSUMED;
                            eaten += 1;
                            self.hud.armed_shard_count = self
                                .hud
                                .armed_shard_count
                                .saturating_sub(u32::from(shards.state[j] == 1));
                            return;
                        }
                        let d = d2.sqrt();
                        let pull = 1500.0 * FIXED_DT * (1.0 / d - 1.0 / SIPHON_RADIUS);
                        shards.vx[j] -= dx * pull;
                        shards.vy[j] -= dy * pull;
                    }
                    if d2 < best_d2 {
                        best_d2 = d2;
                        nearest = Some((dx, dy, d2));
                    }
                });
            if nearest.is_some() || search_radius >= MAX_SEARCH_RADIUS {
                break;
            }
            search_radius *= 2.0;
        }

        if vortex_active && (self.tick.wrapping_add(i as u32) % 12 == 0) {
            self.lattice
                .apply_implosive_force(x, y, 12.0, SIPHON_RADIUS);
        }
        if eaten > 0 {
            *stolen = true;
            let old = self.enemies.eaten_shards[i];
            let total = old.saturating_add(eaten);
            let max_hp = self.enemies.max_hp[i];
            self.enemies.eaten_shards[i] = total;
            self.enemies.hp[i] = (self.enemies.hp[i] + max_hp * 0.04 * eaten as f32).min(max_hp);
            for ring in old / 10..total / 10 {
                self.enemy_ring(i, 8, ring as f32 * FRAC_PI_8, 178.0);
            }
        }
        let target_r = (19.0 + self.enemies.eaten_shards[i] as f32 * 0.65).min(32.0);
        self.enemies.radius[i] += (target_r - self.enemies.radius[i]).max(0.0) * 0.16;

        let dir = if let Some((dx, dy, d2)) = nearest {
            let d = d2.sqrt().max(1.0);
            (dx / d, dy / d)
        } else {
            toward
        };
        (dir.0 * 105.0, dir.1 * 105.0)
    }

    fn step_hex_weaver(&mut self, i: usize, toward: (f32, f32)) -> (f32, f32) {
        if self.advance_enemy_timer(i) >= self.enemy_fire_period(132) {
            let angle = self.tick as f32 * 0.023;
            if self.enemies.ai_state[i] == 0 {
                self.enemy_ring(i, 8, angle, 140.0);
                self.enemy_ring(i, 8, angle + FRAC_PI_8, 220.0);
                self.enemies.ai_state[i] = 1;
            } else {
                self.summon_splitters(i, angle, self.enemies.max_hp[i] * 0.03);
                self.enemies.ai_state[i] = 0;
            }
            self.set_enemy_timer(i, 0);
        }
        (toward.0 * 65.0, toward.1 * 65.0)
    }

    fn step_monolith(&mut self, i: usize, toward: (f32, f32), spiral_volley: bool) -> (f32, f32) {
        let phase = if self.enemies.shield[i] > 0.0 {
            1
        } else if self.enemies.hp[i] > self.enemies.max_hp[i] * 0.45 {
            2
        } else {
            3
        };
        if self.enemies.ai_state[i] != phase {
            self.enemies.ai_state[i] = phase;
            self.set_enemy_timer(i, 0);
        }

        let elapsed = self.advance_enemy_timer(i);
        let spin = self.tick as f32 * 0.025;
        match phase {
            1 => {
                if elapsed >= self.enemy_fire_period(126) {
                    self.enemy_ring(i, 12, spin, 175.0);
                    self.set_enemy_timer(i, 0);
                }
                let cruise = self.tick as f32 * FIXED_DT * 0.28;
                (cruise.cos() * 52.0, cruise.sin() * 35.0)
            }
            2 => {
                if elapsed >= 180 {
                    self.lattice
                        .apply_implosive_force(ARENA_W * 0.5, ARENA_H * 0.5, 64.0, 1150.0);
                    let hp = self.enemies.max_hp[i];
                    self.summon_guard(
                        i,
                        EnemyKind::ShardSiphon,
                        spin + TAU * 0.25,
                        hp * 0.035,
                        19.0,
                    );
                    self.summon_splitters(i, spin, hp * 0.017);
                    self.set_enemy_timer(i, 0);
                }
                let dx = ARENA_W * 0.5 - self.enemies.x[i];
                let dy = ARENA_H * 0.5 - self.enemies.y[i];
                let dist = dx.hypot(dy).max(52.0);
                (dx / dist * 38.0, dy / dist * 38.0)
            }
            _ => {
                // Counter-rotating rings build two spiral arms as the volleys spread.
                if spiral_volley {
                    self.enemy_ring(i, 6, spin, 185.0);
                    self.enemy_ring(i, 6, -spin + FRAC_PI_8, 235.0);
                }
                if elapsed == MONOLITH_WARNING_START {
                    let aim = toward.1.atan2(toward.0);
                    self.enemies.aux_angle[i] = aim;
                    self.enemies.rot[i] = aim;
                }
                if (MONOLITH_WARNING_START..MONOLITH_DASH_START).contains(&elapsed) {
                    (0.0, 0.0)
                } else if (MONOLITH_DASH_START..MONOLITH_DASH_END).contains(&elapsed) {
                    let (sin, cos) = self.enemies.aux_angle[i].sin_cos();
                    (cos * MONOLITH_DASH_SPEED, sin * MONOLITH_DASH_SPEED)
                } else {
                    if elapsed >= MONOLITH_DASH_END {
                        self.set_enemy_timer(i, 0);
                    }
                    (toward.0 * 85.0, toward.1 * 85.0)
                }
            }
        }
    }

    fn summon_splitters(&mut self, i: usize, angle: f32, hp: f32) {
        self.summon_guard(i, EnemyKind::PrismSplitter, angle, hp, 17.0);
        self.summon_guard(i, EnemyKind::PrismSplitter, angle + TAU * 0.5, hp, 17.0);
    }

    fn summon_guard(&mut self, i: usize, kind: EnemyKind, angle: f32, hp: f32, radius: f32) {
        let offset = self.enemies.radius[i] + radius + 18.0;
        self.enemies.spawn(
            kind,
            (self.enemies.x[i] + angle.cos() * offset).clamp(ENEMY_MARGIN, ARENA_W - ENEMY_MARGIN),
            (self.enemies.y[i] + angle.sin() * offset).clamp(ENEMY_MARGIN, ARENA_H - ENEMY_MARGIN),
            hp,
            0.0,
            radius,
        );
    }

    fn enemy_ring(&mut self, i: usize, count: u32, angle: f32, speed: f32) {
        let mirror = self.has_contract(CONTRACT_MIRROR);
        for k in 0..count {
            let (sin, cos) = (angle + k as f32 * TAU / count as f32).sin_cos();
            if let Some(b) = self.bullets.spawn(
                BulletTeam::Enemy,
                3,
                self.enemies.x[i],
                self.enemies.y[i],
                cos * speed,
                sin * speed,
                1.0,
                4.5,
                240,
                1,
            ) {
                self.bullets.rebounds[b] = u8::from(mirror);
            }
        }
    }

    /// Returns whether this hit broke the fracture shield.
    pub(crate) fn hit_enemy(
        enemies: &mut EnemyPool,
        idx: usize,
        raw_dmg: f32,
        is_chain: bool,
    ) -> bool {
        enemies.hit_flash[idx] = 3;
        if enemies.shield[idx] > 0.0 {
            let scale = if is_chain { 3.0 } else { 0.4 };
            enemies.shield[idx] = (enemies.shield[idx] - raw_dmg * scale).max(0.0);
            enemies.shield[idx] == 0.0
        } else {
            enemies.hp[idx] -= raw_dmg;
            false
        }
    }

    pub(crate) fn on_boss_shield_break(&mut self) {
        self.push_audio(AudioEventKind::BossBreak, 1.0, 1.0);
        self.hitstop_ticks = self.hitstop_ticks.max(3);
        self.camera_trauma = 1.0;
    }

    fn kill_enemy(&mut self, idx: usize) {
        let ex = self.enemies.x[idx];
        let ey = self.enemies.y[idx];
        let kind = EnemyKind::from_u8(self.enemies.kind[idx]);
        let extra_shard = usize::from(self.enemies.halo_kill[idx]);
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

        for _ in 0..drop_count + extra_shard {
            let a = self.rng.range_f32(0.0, core::f32::consts::TAU);
            let s = self.rng.range_f32(30.0, 130.0);
            if let Some(j) = self.shards.spawn(ex, ey, a.cos() * s, a.sin() * s, base_xp) {
                self.shards.ttl[j] += 120 * self.loadout.rank_of(MOD_SIPHON_BANE) as u32;
            }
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
        self.push_audio(AudioEventKind::EnemyKill, 0.0, Self::arena_pan(ex));

        if kind == EnemyKind::FinalBossMonolith
            && matches!(self.phase, GamePhase::Playing | GamePhase::LevelUp)
            && !(self.phase == GamePhase::LevelUp && self.levelup_resume == GamePhase::Endless)
        {
            self.phase = GamePhase::Victory;
            self.push_audio(AudioEventKind::BossBreak, 2.0, 1.0);
        } else if kind == EnemyKind::MidBossHexWeaver
            && !self.has_contract(CONTRACT_GLASS)
            && !matches!(self.phase, GamePhase::Victory | GamePhase::GameOver)
        {
            // Award a full level directly. If a chain already opened a choice this tick,
            // preserve that choice and bank the reward.
            if self.phase == GamePhase::LevelUp {
                self.xp += self.xp_next;
            } else {
                self.grant_xp(self.xp_next);
            }
        }
    }

    fn damage_player(&mut self) {
        if self.player_iframes > 0 {
            return;
        }
        self.hp = self.hp.saturating_sub(1);
        if self.loadout.has_evolution(EVO_AEGIS_NOVA) {
            self.aegis_nova();
        }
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

    pub(crate) fn grant_xp(&mut self, amount: f32) {
        self.xp += amount;
        if self.phase == GamePhase::LevelUp && self.upgrade_choices[0].kind == 3 {
            return; // Bank XP without replacing the Act choice.
        }
        if self.xp >= self.xp_next {
            self.xp -= self.xp_next;
            self.level += 1;
            self.xp_next = xp_for_level(self.level);
            self.upgrade_choices = self.loadout.roll_choices_for_mode(&mut self.rng, self.run_mode == RunMode::ZeroGun);
            if matches!(self.phase, GamePhase::Playing | GamePhase::Endless) {
                self.levelup_resume = self.phase;
            }
            self.phase = GamePhase::LevelUp;
            self.push_audio(AudioEventKind::LevelUp, self.level as f32, 1.0);
        }
    }

    pub(crate) fn find_nearest_enemy(&self, x: f32, y: f32, max_r: f32) -> Option<usize> {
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
                if k == EnemyKind::FinalBossMonolith {
                    break;
                }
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
            snap_cooldown_frac: self.snap_cooldown as f32
                / self.loadout.snap_cooldown_ticks() as f32,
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

    pub fn combat_state_is_finite(&self) -> bool {
        if let Some(b) = self.arena_events.bounty {
            if ![b.x, b.y, b.hp, b.max_hp].iter().all(|v| v.is_finite()) {
                return false;
            }
        }
        if ![self.pull_energy, self.fracture.time_scale, self.fracture.pull_anchor.0, self.fracture.pull_anchor.1].into_iter().all(f32::is_finite) {
            return false;
        }
        let e = &self.enemies;
        let s = &self.shards;
        let b = &self.bullets;
        [
            &e.x[..e.len],
            &e.y[..e.len],
            &e.vx[..e.len],
            &e.vy[..e.len],
            &e.hp[..e.len],
            &e.shield[..e.len],
            &e.radius[..e.len],
            &e.state_timer[..e.len],
            &e.aux_angle[..e.len],
            &e.kx[..e.len],
            &e.ky[..e.len],
            &s.x[..s.len],
            &s.y[..s.len],
            &s.vx[..s.len],
            &s.vy[..s.len],
            &b.x[..b.len],
            &b.y[..b.len],
            &b.vx[..b.len],
            &b.vy[..b.len],
            &b.dmg[..b.len],
        ]
        .into_iter()
        .all(|values| values.iter().all(|v| v.is_finite()))
    }

    /// Deterministic state digest for bit-for-bit replay regression tests.
    pub fn state_checksum(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mix = |acc: &mut u64, v: u64| {
            *acc ^= v;
            *acc = acc.wrapping_mul(0x1000_0000_01b3);
        };
        mix(&mut h, self.tick as u64);
        mix(&mut h, self.run_mode as u64);
        mix(&mut h, self.contract_bits() as u64);
        mix(&mut h, self.fracture.pull_hold_ticks as u64);
        mix(&mut h, self.fracture.last_snap as u64);
        mix(&mut h, self.fracture.snap_chain as u64);
        mix(&mut h, self.fracture.pull_exhausted as u64);
        for v in [self.pull_energy, self.fracture.pull_anchor.0, self.fracture.pull_anchor.1, self.fracture.time_scale, self.fracture.volley_clock] {
            mix(&mut h, v.to_bits() as u64);
        }
        mix(&mut h, self.score as u64);
        mix(&mut h, self.level as u64);
        mix(&mut h, self.hp as u64);
        mix(&mut h, self.player_x.to_bits() as u64);
        mix(&mut h, self.player_y.to_bits() as u64);
        mix(&mut h, self.enemies.len as u64);
        mix(&mut h, self.shards.len as u64);
        mix(&mut h, self.chain.max_chain_record as u64);
        mix(&mut h, self.phase as u64);
        mix(&mut h, self.loadout.evolutions_mask as u64);
        mix(&mut h, self.bullet_time as u64);
        mix(&mut h, self.stored_shards as u64);
        mix(&mut h, self.arena_events.next_gate as u64);
        mix(&mut h, self.arena_events.next_bounty as u64);
        mix(&mut h, self.bounty_upgrades as u64);
        for gate in self.arena_events.gates {
            mix(&mut h, gate.expires as u64);
            for v in [gate.x, gate.y, gate.angle] {
                mix(&mut h, v.to_bits() as u64);
            }
        }
        if let Some(b) = self.arena_events.bounty {
            mix(&mut h, b.expires as u64);
            for v in [b.x, b.y, b.hp, b.max_hp] {
                mix(&mut h, v.to_bits() as u64);
            }
        }
        mix(&mut h, self.graze_charge as u64);
        mix(&mut h, self.snap_cooldown as u64);
        mix(&mut h, self.player_iframes as u64);
        for v in [
            self.xp,
            self.multiplier,
            self.orbit_angle,
            self.weapon_fire_cd,
        ] {
            mix(&mut h, v.to_bits() as u64);
        }
        for rank in self
            .loadout
            .weapon_ranks
            .into_iter()
            .chain(self.loadout.module_ranks)
        {
            mix(&mut h, rank as u64);
        }
        for i in 0..self.enemies.len {
            for value in [
                self.enemies.x[i],
                self.enemies.y[i],
                self.enemies.hp[i],
                self.enemies.shield[i],
                self.enemies.radius[i],
                self.enemies.state_timer[i],
            ] {
                mix(&mut h, value.to_bits() as u64);
            }
            mix(&mut h, self.enemies.ai_state[i] as u64);
        }
        for i in 0..self.bullets.len {
            for value in [
                self.bullets.x[i],
                self.bullets.y[i],
                self.bullets.vx[i],
                self.bullets.vy[i],
            ] {
                mix(&mut h, value.to_bits() as u64);
            }
            mix(&mut h, self.bullets.kind[i] as u64);
            mix(&mut h, self.bullets.rebounds[i] as u64);
            mix(&mut h, self.bullets.ttl[i] as u64);
        }
        for i in 0..self.shards.len {
            mix(&mut h, self.shards.x[i].to_bits() as u64);
            mix(&mut h, self.shards.y[i].to_bits() as u64);
            mix(&mut h, self.shards.chain_fire_tick[i] as u64);
            mix(&mut h, self.shards.snap_origin[i] as u64);
        }
        h
    }
}
