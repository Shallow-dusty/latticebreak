//! Fixed-capacity arena objectives. All schedules and expiry windows use combat ticks.
use crate::{
    config::*,
    protocol::{AudioEventKind, GamePhase},
    world::World,
};
use core::f32::consts::TAU;

pub(crate) const EVENT_LIFE: u32 = 22 * 60;
pub(crate) const GATE_HALF: f32 = 65.0;
pub(crate) const BOUNTY_R: f32 = 31.0;
const FIRST_GATE: u32 = 30 * 60;
const BOUNTY_TICKS: [u32; 2] = [165 * 60, 300 * 60];
const GATE_BLAST: f32 = 280.0;

#[derive(Clone, Copy, Default)]
pub(crate) struct Gate {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub expires: u32,
}

#[derive(Clone, Copy)]
pub(crate) struct Bounty {
    pub x: f32,
    pub y: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub expires: u32,
}

pub(crate) struct ArenaEvents {
    pub gates: [Gate; 2],
    pub bounty: Option<Bounty>,
    pub(crate) next_gate: u32,
    pub(crate) next_bounty: usize,
}

impl ArenaEvents {
    pub fn new() -> Self {
        Self {
            gates: [Gate::default(); 2],
            bounty: None,
            next_gate: FIRST_GATE,
            next_bounty: 0,
        }
    }

    pub fn jump(&mut self, tick: u32) {
        *self = Self::new();
        self.next_gate = tick.max(FIRST_GATE);
        self.next_bounty = BOUNTY_TICKS.partition_point(|&due| due <= tick);
    }
}

impl Gate {
    fn crossed(self, from: (f32, f32), to: (f32, f32)) -> bool {
        if from == to {
            return false;
        }
        let (sin, cos) = self.angle.sin_cos();
        let local = |(x, y): (f32, f32)| {
            let (x, y) = (x - self.x, y - self.y);
            (x * cos + y * sin, y * cos - x * sin)
        };
        let a = local(from);
        let b = local(to);
        let radius2 = 24.0_f32.powi(2);
        let gate_distance2 = |(x, y): (f32, f32)| (x.abs() - GATE_HALF).max(0.0).powi(2) + y * y;
        if gate_distance2(a) < radius2 {
            return false;
        }
        if gate_distance2(b) < radius2 {
            return true;
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        if a.1.signum() != b.1.signum() && (a.0 - dx * a.1 / dy).abs() <= GATE_HALF {
            return true;
        }
        // Closest approach of the swept segment to either rounded end of the gate.
        [-GATE_HALF, GATE_HALF].into_iter().any(|end| {
            let t =
                (((end - a.0) * dx - a.1 * dy) / (dx * dx + dy * dy).max(1.0e-8)).clamp(0.0, 1.0);
            (a.0 + dx * t - end).powi(2) + (a.1 + dy * t).powi(2) < radius2
        })
    }
}

impl World {
    /// Low bit: an open gate. Higher bits: seconds left on the current bounty.
    pub fn arena_event_bits(&self) -> u32 {
        let gate = self
            .arena_events
            .gates
            .iter()
            .any(|g| g.expires > self.tick);
        let seconds = self
            .arena_events
            .bounty
            .map_or(0, |b| b.expires.saturating_sub(self.tick).div_ceil(60));
        (seconds << 1) | u32::from(gate)
    }

    pub(crate) fn spawn_arena_events(&mut self) {
        if self.tick >= self.arena_events.next_gate {
            if let Some(i) = self
                .arena_events
                .gates
                .iter()
                .position(|g| g.expires <= self.tick)
            {
                // Keep the whole 130 px span at least 220 px from the arena edge.
                let (x, y) = self.event_position(220.0 + GATE_HALF, 240.0);
                self.arena_events.gates[i] = Gate {
                    x,
                    y,
                    angle: self.rng.range_f32(0.0, TAU),
                    expires: self.tick + EVENT_LIFE,
                };
                self.arena_events.next_gate =
                    self.tick + 38 * 60 + self.rng.range_usize(6 * 60 + 1) as u32;
            }
        }
        if self
            .arena_events
            .bounty
            .is_some_and(|b| b.expires <= self.tick)
        {
            self.arena_events.bounty = None;
        }
        let slot = self.arena_events.next_bounty;
        if BOUNTY_TICKS.get(slot).is_some_and(|&due| self.tick >= due) {
            let (x, y) = self.event_position(225.0, 360.0);
            let hp = [1650.0, 3350.0][slot];
            self.arena_events.bounty = Some(Bounty {
                x,
                y,
                hp,
                max_hp: hp,
                expires: self.tick + EVENT_LIFE,
            });
            self.arena_events.next_bounty += 1;
        }
    }

    fn event_position(&mut self, margin: f32, min_dist: f32) -> (f32, f32) {
        for _ in 0..8 {
            let x = self.rng.range_f32(margin, ARENA_W - margin);
            let y = self.rng.range_f32(margin, ARENA_H - margin);
            if (self.player_x - x).powi(2) + (self.player_y - y).powi(2) >= min_dist * min_dist {
                return (x, y);
            }
        }
        // The farthest inner corner always qualifies, with no unbounded rejection loop.
        (
            if self.player_x > ARENA_W / 2.0 {
                margin
            } else {
                ARENA_W - margin
            },
            if self.player_y > ARENA_H / 2.0 {
                margin
            } else {
                ARENA_H - margin
            },
        )
    }

    pub(crate) fn cross_gates(&mut self, from: (f32, f32)) {
        let to = (self.player_x, self.player_y);
        for i in 0..self.arena_events.gates.len() {
            let g = self.arena_events.gates[i];
            if g.expires <= self.tick || !g.crossed(from, to) {
                continue;
            }
            self.arena_events.gates[i].expires = 0;
            let (sin, cos) = g.angle.sin_cos();
            let damage = 220.0 * self.loadout.damage_multiplier(self.level);
            let mut broke = false;
            let enemies = &mut self.enemies;
            self.enemy_hash
                .query_rect_for_radius(g.x, g.y, GATE_BLAST, |j| {
                    let (dx, dy) = (enemies.x[j] - g.x, enemies.y[j] - g.y);
                    if enemies.hp[j] > 0.0 && dx * dx + dy * dy <= GATE_BLAST * GATE_BLAST {
                        broke |= Self::hit_enemy(enemies, j, damage, false);
                        if enemies.kind[j] < 5 && enemies.kind[j] != 3 {
                            let side = (dy * cos - dx * sin).signum();
                            enemies.kx[j] -= sin * side * 460.0;
                            enemies.ky[j] += cos * side * 460.0;
                        }
                    }
                });
            if broke {
                self.on_boss_shield_break();
            }
            let mut j = 0;
            while j < self.bullets.len {
                if self.bullets.team[j] == 1
                    && (self.bullets.x[j] - g.x).powi(2) + (self.bullets.y[j] - g.y).powi(2)
                        <= GATE_BLAST * GATE_BLAST
                {
                    self.bullets.swap_remove(j);
                } else {
                    j += 1;
                }
            }
            self.scatter_event_shards(g.x, g.y, 14);
            self.multiplier = (self.multiplier + 2.0).min(99.0);
            self.hitstop_ticks = self.hitstop_ticks.max(2);
            self.event_burst(g.x, g.y, 68.0, 320.0, AudioEventKind::GateShattered);
        }
    }

    pub(crate) fn hit_bounty(&mut self, x: f32, y: f32, r: f32, damage: f32, chain: bool) -> bool {
        let Some(b) = &mut self.arena_events.bounty else {
            return false;
        };
        if b.hp <= 0.0 || (b.x - x).powi(2) + (b.y - y).powi(2) > (r + BOUNTY_R).powi(2) {
            return false;
        }
        b.hp -= damage * if chain { 2.5 } else { 1.0 };
        true
    }

    pub(crate) fn settle_bounty(&mut self) {
        let Some(b) = self.arena_events.bounty else {
            return;
        };
        if b.hp > 0.0 {
            return;
        }
        self.arena_events.bounty = None;
        self.scatter_event_shards(b.x, b.y, 24);
        self.score = self
            .score
            .saturating_add(7500 + (self.multiplier * 250.0) as u32);
        if self.phase == GamePhase::LevelUp {
            // Bank a complete additional choice without replacing an already offered card set.
            self.bounty_upgrades = self.bounty_upgrades.saturating_add(1);
        } else if matches!(self.phase, GamePhase::Playing | GamePhase::Endless) {
            self.grant_xp(self.xp_next);
        }
        self.event_burst(b.x, b.y, 55.0, 270.0, AudioEventKind::BountyHarvested);
    }

    fn scatter_event_shards(&mut self, x: f32, y: f32, count: u32) {
        let offset = self.rng.range_f32(0.0, TAU);
        for i in 0..count {
            let (s, c) = (offset + i as f32 * TAU / count as f32).sin_cos();
            let r = self.rng.range_f32(46.0, 82.0);
            if let Some(j) = self
                .shards
                .spawn(x + c * r, y + s * r, c * 55.0, s * 55.0, 2.8)
            {
                self.shards.gold[j] = true;
            }
        }
    }

    fn event_burst(&mut self, x: f32, y: f32, force: f32, r: f32, kind: AudioEventKind) {
        self.lattice.apply_explosive_force(x, y, force, r);
        self.camera_trauma = self.camera_trauma.max(0.60);
        self.chroma_aberration = self.chroma_aberration.max(0.32);
        for (scale, life, color) in [
            (r * 0.32, 0.28, COL_DECAY_GOLD),
            (r * 0.23, 0.38, COL_DECAY_CYAN),
        ] {
            self.particles
                .emit(x, y, 0.0, 0.0, scale, life, 0.0, color, 7);
        }
        self.push_audio(kind, 1.0, Self::arena_pan(x));
    }
}
