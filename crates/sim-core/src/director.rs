//! 8-Minute Four-Act Wave Director + Mid-Boss (3:45) & Final Boss (6:30) Scheduler.
//! Balance curves match `verify_design_math.py`.

use crate::config::{ARENA_H, ARENA_W, FIXED_DT};
use crate::entities::{EnemyKind, EnemyPool};
use crate::rng::Rng;

pub struct WaveDirector {
    pub act: u32, // 1..=4 (5 = Endless Overclock)
    spawn_accum: f32,
    pub mid_boss_spawned: bool,
    pub final_boss_spawned: bool,
}

impl WaveDirector {
    pub fn new() -> Self {
        Self {
            act: 1,
            spawn_accum: 0.0,
            mid_boss_spawned: false,
            final_boss_spawned: false,
        }
    }

    pub fn reset(&mut self) {
        self.act = 1;
        self.spawn_accum = 0.0;
        self.mid_boss_spawned = false;
        self.final_boss_spawned = false;
    }

    /// Jumps straight to Act 1..=4 (used by `window.__LATTICE_DEBUG__.jumpToWave` & Devin QA).
    pub fn jump_to_act(&mut self, act: u32) -> u32 {
        let clamped = act.clamp(1, 4);
        self.act = clamped;
        self.spawn_accum = 0.0;
        self.mid_boss_spawned = clamped >= 3;
        self.final_boss_spawned = false;
        match clamped {
            1 => 0,
            2 => 120 * 60,
            3 => 240 * 60,
            _ => 390 * 60,
        }
    }

    pub fn step(&mut self, tick: u32, endless: bool, wave_scale: f32, enemies: &mut EnemyPool, rng: &mut Rng) {
        let sec = tick as f32 * FIXED_DT;
        let m = sec / 60.0;

        self.act = if endless { 5 } else {
            match tick {
                0..=7199 => 1,
                7200..=14399 => 2,
                14400..=21599 => 3,
                21600..=28800 => 4,
                _ => 5,
            }
        };

        // Boss milestones run before regular waves and retry if the fixed pool is full.
        if !self.mid_boss_spawned && tick >= 225 * 60 {
            self.mid_boss_spawned = enemies
                .spawn(
                    EnemyKind::MidBossHexWeaver,
                    ARENA_W * 0.5,
                    120.0,
                    3200.0,
                    0.0,
                    34.0,
                )
                .is_some();
        }
        if !self.final_boss_spawned && tick >= 390 * 60 {
            self.final_boss_spawned = enemies
                .spawn(
                    EnemyKind::FinalBossMonolith,
                    ARENA_W * 0.5,
                    160.0,
                    85000.0,
                    75000.0,
                    46.0,
                )
                .is_some();
        }

        // Verified piecewise spawn-rate & HP escalation (see verify_design_math.py)
        let (spawn_rate, base_hp) = if m < 2.0 {
            (2.8 + 5.0 * m, 15.0 * (1.0 + 0.50 * m))
        } else if m < 4.0 {
            let mut r = 12.8 + 8.5 * (m - 2.0);
            if (3.60..=3.95).contains(&m) {
                r += 9.0;
            }
            (r, 31.0 * (1.0 + 0.65 * (m - 2.0)))
        } else if m < 6.5 {
            (29.8 + 11.5 * (m - 4.0), 72.0 * (1.0 + 0.68 * (m - 4.0)))
        } else {
            let extra = (m - 6.5).max(0.0);
            (34.0 + 7.0 * extra, 195.0 * (1.0 + 0.30 * extra))
        };

        let spawn_rate = if endless {
            spawn_rate * 1.28
        } else {
            spawn_rate
        };
        self.spawn_accum += spawn_rate * FIXED_DT * wave_scale;
        while self.spawn_accum >= 1.0 {
            self.spawn_accum -= 1.0;
            let (sx, sy) = Self::random_perimeter_point(rng);
            let kind = self.pick_enemy_kind(m, rng);
            let (hp_mult, radius) = match kind {
                EnemyKind::SwarmDrifter => (1.0, 11.0),
                EnemyKind::HexOrbiter => (2.1, 16.0),
                EnemyKind::PrismSplitter => (1.8, 17.0),
                EnemyKind::BeamLancer => (1.5, 13.0),
                EnemyKind::ShardSiphon => (2.8, 19.0),
                _ => (1.0, 14.0),
            };
            enemies.spawn(kind, sx, sy, base_hp * hp_mult, 0.0, radius);
        }
    }

    fn pick_enemy_kind(&self, minutes: f32, rng: &mut Rng) -> EnemyKind {
        let roll = rng.next_f32();
        if minutes < 1.0 {
            EnemyKind::SwarmDrifter
        } else if minutes < 2.0 {
            if roll < 0.82 { EnemyKind::SwarmDrifter } else { EnemyKind::PrismSplitter }
        } else if minutes < 4.0 {
            if roll < 0.58 {
                EnemyKind::SwarmDrifter
            } else if roll < 0.76 {
                EnemyKind::PrismSplitter
            } else if roll < 0.90 {
                EnemyKind::HexOrbiter
            } else {
                EnemyKind::BeamLancer
            }
        } else {
            if roll < 0.48 {
                EnemyKind::SwarmDrifter
            } else if roll < 0.66 {
                EnemyKind::PrismSplitter
            } else if roll < 0.80 {
                EnemyKind::HexOrbiter
            } else if roll < 0.92 {
                EnemyKind::BeamLancer
            } else {
                EnemyKind::ShardSiphon
            }
        }
    }

    fn random_perimeter_point(rng: &mut Rng) -> (f32, f32) {
        let margin = 24.0;
        match rng.range_usize(4) {
            0 => (rng.range_f32(margin, ARENA_W - margin), margin),
            1 => (rng.range_f32(margin, ARENA_W - margin), ARENA_H - margin),
            2 => (margin, rng.range_f32(margin, ARENA_H - margin)),
            _ => (ARENA_W - margin, rng.range_f32(margin, ARENA_H - margin)),
        }
    }
}

impl Default for WaveDirector {
    fn default() -> Self {
        Self::new()
    }
}
