//! Pre-allocated Structure-of-Arrays (SoA) entity pools (0 runtime heap allocations).

use crate::config::{
    ARENA_H, ARENA_W, MAX_BULLETS, MAX_ENEMIES, MAX_PARTICLES, MAX_SHARDS, SHARD_LIFETIME_TICKS,
};

pub(crate) const ENEMY_MARGIN: f32 = 16.0;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    SwarmDrifter = 0,
    HexOrbiter = 1,
    PrismSplitter = 2,
    BeamLancer = 3,
    ShardSiphon = 4,
    MidBossHexWeaver = 5,
    FinalBossMonolith = 6,
}

impl EnemyKind {
    pub(crate) fn movement_bounds(self) -> (f32, f32, f32, f32) {
        match self {
            Self::MidBossHexWeaver | Self::FinalBossMonolith => {
                (150.0, ARENA_W - 150.0, 210.0, ARENA_H - 130.0)
            }
            _ => (
                ENEMY_MARGIN,
                ARENA_W - ENEMY_MARGIN,
                ENEMY_MARGIN,
                ARENA_H - ENEMY_MARGIN,
            ),
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::SwarmDrifter,
            1 => Self::HexOrbiter,
            2 => Self::PrismSplitter,
            3 => Self::BeamLancer,
            4 => Self::ShardSiphon,
            5 => Self::MidBossHexWeaver,
            _ => Self::FinalBossMonolith,
        }
    }
}

pub struct EnemyPool {
    pub len: usize,
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub hp: Vec<f32>,
    pub max_hp: Vec<f32>,
    pub shield: Vec<f32>,     // Monolith Prism fracture shield (3x dmg from Chain Detonations!)
    pub max_shield: Vec<f32>,
    pub radius: Vec<f32>,
    pub rot: Vec<f32>,
    pub state_timer: Vec<f32>, // Telegraph timer / attack cooldown / phase timer
    pub aux_angle: Vec<f32>,   // Locked aim angle during >=600ms Lancer telegraph
    pub kind: Vec<u8>,
    pub ai_state: Vec<u8>,     // 0=chase, 1=telegraph, 2=dash/attack
    pub hit_flash: Vec<u8>,    // Countdown frames for brief hit highlight
    pub eaten_shards: Vec<u16>,// Shard Siphon stored shards (drops 150% on death!)
    pub kx: Vec<f32>,
    pub ky: Vec<f32>,
    pub halo_kill: Vec<bool>,
}

impl EnemyPool {
    pub fn new() -> Self {
        Self {
            len: 0,
            x: vec![0.0; MAX_ENEMIES],
            y: vec![0.0; MAX_ENEMIES],
            vx: vec![0.0; MAX_ENEMIES],
            vy: vec![0.0; MAX_ENEMIES],
            hp: vec![0.0; MAX_ENEMIES],
            max_hp: vec![0.0; MAX_ENEMIES],
            shield: vec![0.0; MAX_ENEMIES],
            max_shield: vec![0.0; MAX_ENEMIES],
            radius: vec![0.0; MAX_ENEMIES],
            rot: vec![0.0; MAX_ENEMIES],
            state_timer: vec![0.0; MAX_ENEMIES],
            aux_angle: vec![0.0; MAX_ENEMIES],
            kind: vec![0; MAX_ENEMIES],
            ai_state: vec![0; MAX_ENEMIES],
            hit_flash: vec![0; MAX_ENEMIES],
            eaten_shards: vec![0; MAX_ENEMIES],
            kx: vec![0.0; MAX_ENEMIES],
            ky: vec![0.0; MAX_ENEMIES],
            halo_kill: vec![false; MAX_ENEMIES],
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn spawn(
        &mut self,
        kind: EnemyKind,
        x: f32,
        y: f32,
        hp: f32,
        shield: f32,
        radius: f32,
    ) -> Option<usize> {
        if self.len >= MAX_ENEMIES {
            return None;
        }
        let i = self.len;
        self.len += 1;
        if matches!(
            kind,
            EnemyKind::MidBossHexWeaver | EnemyKind::FinalBossMonolith
        ) {
            let (min_x, max_x, min_y, max_y) = kind.movement_bounds();
            self.x[i] = x.clamp(min_x, max_x);
            self.y[i] = y.clamp(min_y, max_y);
        } else {
            self.x[i] = x;
            self.y[i] = y;
        }
        self.vx[i] = 0.0;
        self.vy[i] = 0.0;
        self.hp[i] = hp;
        self.max_hp[i] = hp;
        self.shield[i] = shield;
        self.max_shield[i] = shield;
        self.radius[i] = radius;
        self.rot[i] = 0.0;
        self.state_timer[i] = 0.0;
        self.aux_angle[i] = 0.0;
        self.kind[i] = kind as u8;
        self.ai_state[i] = 0;
        self.hit_flash[i] = 0;
        self.eaten_shards[i] = 0;
        self.kx[i] = 0.0;
        self.ky[i] = 0.0;
        self.halo_kill[i] = false;
        Some(i)
    }

    #[inline]
    pub fn swap_remove(&mut self, idx: usize) {
        let last = self.len - 1;
        if idx != last {
            self.x[idx] = self.x[last];
            self.y[idx] = self.y[last];
            self.vx[idx] = self.vx[last];
            self.vy[idx] = self.vy[last];
            self.hp[idx] = self.hp[last];
            self.max_hp[idx] = self.max_hp[last];
            self.shield[idx] = self.shield[last];
            self.max_shield[idx] = self.max_shield[last];
            self.radius[idx] = self.radius[last];
            self.rot[idx] = self.rot[last];
            self.state_timer[idx] = self.state_timer[last];
            self.aux_angle[idx] = self.aux_angle[last];
            self.kind[idx] = self.kind[last];
            self.ai_state[idx] = self.ai_state[last];
            self.hit_flash[idx] = self.hit_flash[last];
            self.eaten_shards[idx] = self.eaten_shards[last];
            self.kx[idx] = self.kx[last];
            self.ky[idx] = self.ky[last];
            self.halo_kill[idx] = self.halo_kill[last];
        }
        self.len -= 1;
    }
}

/// Volatile Shards dropped by slain enemies — core of the Shard Dilemma!
/// `state`: 0 = dormant (cyan), 1 = armed in Snap radius (gold), 2 = queued for chain detonation.
pub struct ShardPool {
    pub len: usize,
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub xp_value: Vec<f32>,
    pub ttl: Vec<u32>,
    pub chain_fire_tick: Vec<u32>,
    pub chain_hop: Vec<u16>,
    pub(crate) snap_origin: Vec<u32>,
    pub(crate) gold: Vec<bool>,
    pub state: Vec<u8>,
}

impl ShardPool {
    pub fn new() -> Self {
        Self {
            len: 0,
            x: vec![0.0; MAX_SHARDS],
            y: vec![0.0; MAX_SHARDS],
            vx: vec![0.0; MAX_SHARDS],
            vy: vec![0.0; MAX_SHARDS],
            xp_value: vec![0.0; MAX_SHARDS],
            ttl: vec![0; MAX_SHARDS],
            chain_fire_tick: vec![0; MAX_SHARDS],
            chain_hop: vec![0; MAX_SHARDS],
            snap_origin: vec![0; MAX_SHARDS],
            gold: vec![false; MAX_SHARDS],
            state: vec![0; MAX_SHARDS],
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn spawn(&mut self, x: f32, y: f32, vx: f32, vy: f32, xp_value: f32) -> Option<usize> {
        if self.len >= MAX_SHARDS {
            // Merge into oldest non-detonating shard instead of silently losing XP!
            for i in 0..self.len {
                if self.state[i] != 2 {
                    self.xp_value[i] += xp_value;
                    self.ttl[i] = SHARD_LIFETIME_TICKS;
                    return Some(i);
                }
            }
            return None;
        }
        let i = self.len;
        self.len += 1;
        self.x[i] = x;
        self.y[i] = y;
        self.vx[i] = vx;
        self.vy[i] = vy;
        self.xp_value[i] = xp_value;
        self.ttl[i] = SHARD_LIFETIME_TICKS;
        self.chain_fire_tick[i] = 0;
        self.chain_hop[i] = 0;
        self.snap_origin[i] = 0;
        self.gold[i] = false;
        self.state[i] = 0;
        Some(i)
    }

    #[inline]
    pub fn swap_remove(&mut self, idx: usize) {
        let last = self.len - 1;
        if idx != last {
            self.x[idx] = self.x[last];
            self.y[idx] = self.y[last];
            self.vx[idx] = self.vx[last];
            self.vy[idx] = self.vy[last];
            self.xp_value[idx] = self.xp_value[last];
            self.ttl[idx] = self.ttl[last];
            self.chain_fire_tick[idx] = self.chain_fire_tick[last];
            self.chain_hop[idx] = self.chain_hop[last];
            self.snap_origin[idx] = self.snap_origin[last];
            self.gold[idx] = self.gold[last];
            self.state[idx] = self.state[last];
        }
        self.len -= 1;
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulletTeam {
    Player = 0,
    Enemy = 1,
}

pub struct BulletPool {
    pub len: usize,
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub dmg: Vec<f32>,
    pub radius: Vec<f32>,
    pub ttl: Vec<u16>,
    pub team: Vec<u8>,
    pub pierce: Vec<u8>,
    pub rebounds: Vec<u8>,
    pub grazed: Vec<u8>, // Ensures each enemy bullet grants graze bonus once
    pub kind: Vec<u8>,   // 0=lance, 1=flak, 2=mortar, 3=enemy_orb, 4=chain_shrapnel
}

impl BulletPool {
    pub fn new() -> Self {
        Self {
            len: 0,
            x: vec![0.0; MAX_BULLETS],
            y: vec![0.0; MAX_BULLETS],
            vx: vec![0.0; MAX_BULLETS],
            vy: vec![0.0; MAX_BULLETS],
            dmg: vec![0.0; MAX_BULLETS],
            radius: vec![0.0; MAX_BULLETS],
            ttl: vec![0; MAX_BULLETS],
            team: vec![0; MAX_BULLETS],
            pierce: vec![0; MAX_BULLETS],
            rebounds: vec![0; MAX_BULLETS],
            grazed: vec![0; MAX_BULLETS],
            kind: vec![0; MAX_BULLETS],
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn spawn(
        &mut self,
        team: BulletTeam,
        kind: u8,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        dmg: f32,
        radius: f32,
        ttl: u16,
        pierce: u8,
    ) -> Option<usize> {
        if self.len >= MAX_BULLETS {
            return None;
        }
        let i = self.len;
        self.len += 1;
        self.x[i] = x;
        self.y[i] = y;
        self.vx[i] = vx;
        self.vy[i] = vy;
        self.dmg[i] = dmg;
        self.radius[i] = radius;
        self.ttl[i] = ttl;
        self.team[i] = team as u8;
        self.pierce[i] = pierce;
        self.rebounds[i] = 0;
        self.grazed[i] = 0;
        self.kind[i] = kind;
        Some(i)
    }

    #[inline]
    pub fn swap_remove(&mut self, idx: usize) {
        let last = self.len - 1;
        if idx != last {
            self.x[idx] = self.x[last];
            self.y[idx] = self.y[last];
            self.vx[idx] = self.vx[last];
            self.vy[idx] = self.vy[last];
            self.dmg[idx] = self.dmg[last];
            self.radius[idx] = self.radius[last];
            self.ttl[idx] = self.ttl[last];
            self.team[idx] = self.team[last];
            self.pierce[idx] = self.pierce[last];
            self.rebounds[idx] = self.rebounds[last];
            self.grazed[idx] = self.grazed[last];
            self.kind[idx] = self.kind[last];
        }
        self.len -= 1;
    }
}

/// Fixed-capacity ring buffer for visual juice particles & expanding shock rings.
/// Overwrites oldest slot on overflow — guaranteed O(1) and never blocks simulation.
pub struct ParticleRing {
    pub(crate) enabled: bool,
    pub active_count: usize,
    cursor: usize,
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub size: Vec<f32>,
    pub life: Vec<f32>,
    pub max_life: Vec<f32>,
    pub rot: Vec<f32>,
    pub rgba: Vec<u32>,
    pub shape_id: Vec<u8>,
}

impl ParticleRing {
    pub fn new() -> Self {
        Self {
            active_count: 0,
            cursor: 0,
            enabled: true,
            x: vec![0.0; MAX_PARTICLES],
            y: vec![0.0; MAX_PARTICLES],
            vx: vec![0.0; MAX_PARTICLES],
            vy: vec![0.0; MAX_PARTICLES],
            size: vec![0.0; MAX_PARTICLES],
            life: vec![0.0; MAX_PARTICLES],
            max_life: vec![1.0; MAX_PARTICLES],
            rot: vec![0.0; MAX_PARTICLES],
            rgba: vec![0; MAX_PARTICLES],
            shape_id: vec![0; MAX_PARTICLES],
        }
    }

    pub fn clear(&mut self) {
        self.life.fill(0.0);
        self.active_count = 0;
        self.cursor = 0;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn emit(
        &mut self,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        size: f32,
        max_life: f32,
        rot: f32,
        rgba: u32,
        shape_id: u8,
    ) {
        if !self.enabled {
            return;
        }
        let i = self.cursor;
        self.cursor = (self.cursor + 1) % MAX_PARTICLES;
        self.x[i] = x;
        self.y[i] = y;
        self.vx[i] = vx;
        self.vy[i] = vy;
        self.size[i] = size;
        self.life[i] = max_life;
        self.max_life[i] = max_life.max(0.01);
        self.rot[i] = rot;
        self.rgba[i] = rgba;
        self.shape_id[i] = shape_id;
    }

    pub fn step(&mut self, dt: f32) {
        if !self.enabled {
            return;
        }
        let mut alive = 0usize;
        for i in 0..MAX_PARTICLES {
            if self.life[i] > 0.0 {
                self.life[i] -= dt;
                if self.life[i] > 0.0 {
                    self.x[i] += self.vx[i] * dt;
                    self.y[i] += self.vy[i] * dt;
                    self.vx[i] *= 0.94;
                    self.vy[i] *= 0.94;
                    alive += 1;
                }
            }
        }
        self.active_count = alive;
    }
}
