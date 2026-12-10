//! Built-in deterministic Auto-Playtest Bot (for `sim-cli` Monte Carlo QA & Devin T4 GPU demos).
//! Profiles: 0=Off, 1=Casual (passive), 2=Balanced, 3=Skilled (herds & snaps big shard clusters).

use crate::builds::*;
use crate::config::{ARENA_H, ARENA_W, PLAYER_SNAP_DIST};
use crate::entities::EnemyKind;
use crate::protocol::{InputFrame, INPUT_MANUAL_AIM, INPUT_PULL, INPUT_SNAP};
use crate::world::{monolith_warning_ticks, RunMode, World, LANCER_DASH_LENGTH, MONOLITH_DASH_LENGTH};

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BotProfile {
    Off = 0,
    Casual = 1,
    Balanced = 2,
    Skilled = 3,
}

impl BotProfile {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::Casual,
            2 => Self::Balanced,
            3 => Self::Skilled,
            _ => Self::Off,
        }
    }
}

// Eight headings (and the desired direction) keep the planner bounded under dense waves.
const HEADINGS: [(f32, f32); 8] = [
    (1.0, 0.0),
    (0.7071, 0.7071),
    (0.0, 1.0),
    (-0.7071, 0.7071),
    (-1.0, 0.0),
    (-0.7071, -0.7071),
    (0.0, -1.0),
    (0.7071, -0.7071),
];

fn norm(x: f32, y: f32) -> (f32, f32) {
    let d = (x * x + y * y).sqrt().max(0.0001);
    (x / d, y / d)
}

pub fn compute_bot_input(w: &World, profile: BotProfile) -> InputFrame {
    if profile == BotProfile::Off {
        return InputFrame::default();
    }
    let (px, py) = (w.player_x, w.player_y);
    let skilled = profile == BotProfile::Skilled;
    let zero_gun = w.run_mode == RunMode::ZeroGun;
    let physics = skilled && zero_gun;
    let casual = profile == BotProfile::Casual;
    let reach = if skilled { 400.0 } else { 310.0 };
    let mut cells = [(0_u16, 0.0_f32, 0.0_f32); 48];
    let mut nearby_shards = 0;
    for i in 0..w.shards.len {
        if w.shards.state[i] == 2 {
            continue;
        }
        let (x, y) = (w.shards.x[i], w.shards.y[i]);
        let d2 = (x - px).powi(2) + (y - py).powi(2);
        if d2 < reach * reach {
            let cell = ((y / 180.0) as usize).min(5) * 8 + ((x / 240.0) as usize).min(7);
            cells[cell].0 += 1;
            cells[cell].1 += x;
            cells[cell].2 += y;
            if d2 < 300.0 * 300.0 {
                nearby_shards += 1;
            }
        }
    }

    let drift = w.tick as f32 * 0.012;
    let mut desired = norm(
        960.0 + 520.0 * drift.cos() - px,
        540.0 + 280.0 * drift.sin() - py,
    );
    let mut best_shards = 0.0;
    for (count, x, y) in cells {
        if count == 0 {
            continue;
        }
        let (dx, dy) = (x / count as f32 - px, y / count as f32 - py);
        let d2 = dx * dx + dy * dy;
        let value = (count as f32).sqrt() / (64.0 + d2.sqrt());
        if value > best_shards {
            best_shards = value;
            desired = norm(dx, dy);
        }
    }

    let mut threat = [(0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32); 64];
    let mut count = 0;
    let mut aim = (px + desired.0 * 200.0, py + desired.1 * 200.0);
    let mut aim_score = f32::INFINITY;
    let mut imminent = false;
    let mut objective_unsafe = false;
    for i in 0..w.enemies.len {
        let (x, y) = (w.enemies.x[i], w.enemies.y[i]);
        let dx = x - px;
        let dy = y - py;
        let d2 = dx * dx + dy * dy;
        let kind = EnemyKind::from_u8(w.enemies.kind[i]);
        let state = w.enemies.ai_state[i];
        let mut priority = 1.0;
        if !casual && kind == EnemyKind::ShardSiphon && d2 < 590.0 * 590.0 {
            priority = 0.33 / (1.0 + 0.05 * w.enemies.eaten_shards[i] as f32);
        } else if !casual && kind == EnemyKind::FinalBossMonolith {
            priority = if w.enemies.shield[i] == 0.0 && skilled {
                0.11
            } else {
                0.54
            };
        }
        if d2 * priority < aim_score {
            aim_score = d2 * priority;
            aim = (x, y);
        }
        let r = w.enemies.radius[i] + if skilled { 30.0 } else { 23.0 };
        if d2 < (r + if physics { 62.0 } else { 12.0 }).powi(2) {
            imminent = true;
        }
        objective_unsafe |= skilled && d2 < (r + 28.0).powi(2);
        if d2 < 210.0 * 210.0 && count < 48 {
            threat[count] = (x, y, w.enemies.vx[i], w.enemies.vy[i], r);
            count += 1;
        }
        if !casual {
            let beam = if kind == EnemyKind::BeamLancer && state == 1 {
                LANCER_DASH_LENGTH
            } else if kind == EnemyKind::FinalBossMonolith
                && state == 3
                && monolith_warning_ticks(w.enemies.state_timer[i]).is_some()
            {
                MONOLITH_DASH_LENGTH
            } else {
                0.0
            };
            if beam > 0.0 {
                let (s, c) = w.enemies.aux_angle[i].sin_cos();
                let along = -dx * c - dy * s;
                let across = dx * s - dy * c;
                if along > -25.0 && along < beam + 55.0 && across.abs() < 65.0 {
                    let sign = if across < 0.0 { -1.0 } else { 1.0 };
                    desired = (-s * sign, c * sign);
                    objective_unsafe = true;
                    // Fill with samples along the ray so the heading scorer avoids stepping back onto it.
                    for delta in [-75.0, 0.0, 75.0] {
                        if count < 48 {
                            let at = (along + delta).clamp(0.0, beam);
                            threat[count] = (x + c * at, y + s * at, 0.0, 0.0, r + 18.0);
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    for i in 0..w.bullets.len {
        if w.bullets.team[i] != 1 || w.bullets.ttl[i] == 0 {
            continue;
        }
        let (x, y) = (w.bullets.x[i], w.bullets.y[i]);
        let (rx, ry) = (x - px, y - py);
        let d2 = rx * rx + ry * ry;
        if skilled && d2 < 190.0_f32.powi(2) {
            let (vx, vy) = (w.bullets.vx[i], w.bullets.vy[i]);
            let t = (-(rx * vx + ry * vy) / (vx * vx + vy * vy).max(1.0)).clamp(0.0, 0.18);
            objective_unsafe |= d2 < 50.0_f32.powi(2)
                || (rx + vx * t).powi(2) + (ry + vy * t).powi(2) < 36.0_f32.powi(2);
        }
        if count == threat.len() {
            continue;
        }
        let bullet_notice = if skilled || casual {
            190.0_f32
        } else {
            113.0_f32
        };
        if d2 < bullet_notice * bullet_notice {
            if d2 < 30.0 * 30.0 {
                imminent = true;
            }
            threat[count] = (
                x,
                y,
                w.bullets.vx[i],
                w.bullets.vy[i],
                w.bullets.radius[i] + if skilled { 23.0 } else { 17.0 },
            );
            count += 1;
        }
    }

    // Objectives change intent, never bypass the heading scorer or emergency Snap.
    if skilled && !objective_unsafe {
        if let Some(b) = w
            .arena_events
            .bounty
            .filter(|b| b.expires > w.tick && b.hp > 0.0)
        {
            let (dx, dy) = (b.x - px, b.y - py);
            let d2 = dx * dx + dy * dy;
            if d2 < 580.0_f32.powi(2) {
                aim = (b.x, b.y);
                if d2 > 135.0_f32.powi(2) {
                    desired = norm(dx, dy);
                }
            }
        }
        let mut nearest = if zero_gun { f32::INFINITY } else { 740.0_f32.powi(2) };
        for g in w.arena_events.gates.iter().filter(|g| g.expires > w.tick) {
            let (dx, dy) = (g.x - px, g.y - py);
            let d2 = dx * dx + dy * dy;
            if d2 < nearest {
                nearest = d2;
                desired = norm(dx, dy);
            }
        }
    }

    let mut heading = desired;
    let mut best = f32::NEG_INFINITY;
    for (dx, dy) in HEADINGS.into_iter().chain([desired]) {
        let (ex, ey) = (
            (px + dx * 104.0).clamp(24.0, ARENA_W - 24.0),
            (py + dy * 104.0).clamp(24.0, ARENA_H - 24.0),
        );
        let wall = ex.min(ARENA_W - ex).min(ey.min(ARENA_H - ey));
        let mut score = 1.9 * (dx * desired.0 + dy * desired.1)
            + wall.min(if physics { 180.0 } else { 148.0 }) * if physics { 0.024 } else { 0.016 };
        for &(x, y, vx, vy, r) in &threat[..count] {
            let (rx, ry) = (px - x, py - y);
            let (vx, vy) = ((ex - px) * 3.08 - vx, (ey - py) * 3.08 - vy);
            let closest = (-(rx * vx + ry * vy) / (vx * vx + vy * vy).max(1.0))
                .clamp(0.045, if skilled { 0.38 } else { 0.29 });
            let sep2 = (rx + vx * closest).powi(2) + (ry + vy * closest).powi(2);
            let end2 = (ex - x).powi(2) + (ey - y).powi(2);
            score -= (if physics { 4.2 } else { 3.2 }) * (r * r / (sep2 + 0.7 * r * r)) + 0.7 * (r * r / (end2 + r * r));
        }
        if score > best {
            best = score;
            heading = (dx, dy);
        }
    }

    let mut flags = INPUT_MANUAL_AIM;
    if w.snap_cooldown == 0 {
        let emergency = imminent
            && if casual {
                w.hp <= 2 && best < -9.25
            } else {
                best < if physics { -1.2 } else { -2.7 }
            };
        if emergency {
            flags |= INPUT_SNAP;
        }
        let min_seeds = if skilled && zero_gun { 4 } else if skilled { 6 } else { 16 };
        if !casual && nearby_shards >= min_seeds && (!skilled || w.tick % 5 == 0 || emergency) {
            let mut best_snap = 0;
            let mut snap_dir = heading;
            let radius2 = w.loadout.snap_radius().powi(2);
            for (dx, dy) in HEADINGS {
                let x = (px + PLAYER_SNAP_DIST * dx).clamp(24.0, ARENA_W - 24.0);
                let y = (py + PLAYER_SNAP_DIST * dy).clamp(24.0, ARENA_H - 24.0);
                if threat[..count].iter().any(|&(tx, ty, _, _, r)| {
                    (tx - x).powi(2) + (ty - y).powi(2) < (r + 18.0).powi(2)
                }) {
                    continue;
                }
                let (hx, hy) = ((px + x) * 0.5, (py + y) * 0.5);
                let mut seeds = 0;
                for i in 0..w.shards.len {
                    if w.shards.state[i] == 2 {
                        continue;
                    }
                    let (sx, sy) = (w.shards.x[i], w.shards.y[i]);
                    if (sx - x).powi(2) + (sy - y).powi(2) <= radius2
                        || (sx - hx).powi(2) + (sy - hy).powi(2) <= radius2
                    {
                        seeds += 1;
                    }
                }
                if seeds > best_snap {
                    best_snap = seeds;
                    snap_dir = (dx, dy);
                }
            }
            if best_snap >= min_seeds
                && (nearby_shards >= if zero_gun && skilled { 5 } else if skilled { 15 } else { 19 } || emergency)
            {
                flags |= INPUT_SNAP;
                heading = snap_dir;
            }
        }
    }

    if skilled && !objective_unsafe && flags & INPUT_SNAP == 0 {
        let hold = w.fracture.pull_hold_ticks;
        if (1..22).contains(&hold) {
            aim = w.fracture.pull_anchor;
            flags |= INPUT_PULL;
        } else if hold == 0 && w.tick % 12 == 0 && w.snap_cooldown <= 38
            && w.pull_energy > 0.36 && (if zero_gun { 4..=16 } else { 6..=19 }).contains(&nearby_shards)
        {
            let mut spread_count = 0;
            let mut sum = (0.0, 0.0);
            for i in 0..w.shards.len {
                let (x, y) = (w.shards.x[i], w.shards.y[i]);
                let d2 = (x - px).powi(2) + (y - py).powi(2);
                if w.shards.state[i] != 2 && (105.0_f32.powi(2)..320.0_f32.powi(2)).contains(&d2) {
                    sum.0 += x;
                    sum.1 += y;
                    spread_count += 1;
                }
            }
            if spread_count >= 4 {
                let n = spread_count as f32;
                let (dx, dy) = norm(sum.0 / n - px, sum.1 / n - py);
                aim = (px + dx * 177.0, py + dy * 177.0);
                flags |= INPUT_PULL;
            }
        }
    }

    InputFrame {
        move_x: heading.0,
        move_y: heading.1,
        aim_x: aim.0,
        aim_y: aim.1,
        flags,
    }
}

pub fn choose_bot_upgrade(world: &World, profile: BotProfile) -> u32 {
    if profile == BotProfile::Casual {
        // Casual chooses the first direct upgrade rather than building a chain engine.
        return world
            .upgrade_choices
            .iter()
            .position(|c| c.item_id != 0 && c.kind != 2)
            .unwrap_or(0) as u32;
    }
    let mut best = i32::MIN;
    let mut slot = 0;
    for (i, c) in world.upgrade_choices.iter().enumerate() {
        let base = match c.item_id {
            0 => -1000,
            201..=208 => 200,
            CONTRACT_WELL => 185,
            CONTRACT_GLASS if world.run_mode == RunMode::ZeroGun => 190,
            CONTRACT_MIRROR => 155,
            CONTRACT_TIME => 135,
            CONTRACT_GLASS => 115,
            WPN_PRISM_LANCE => 90,
            WPN_PULSE_MORTAR => 78,
            WPN_ARC_WHIP => 75,
            MOD_CHAIN_AMPLIFIER => 70,
            MOD_STATIC_OVERLOAD => 67,
            MOD_VELOCITY_COIL => 64,
            MOD_SIPHON_BANE => {
                if profile == BotProfile::Skilled {
                    74
                } else {
                    55
                }
            }
            MOD_PIERCE_LENS => 63,
            WPN_FLAK_SCATTER | WPN_ORBIT_SAW => 60,
            MOD_REFRACTOR_SPLIT => 35,
            _ => 44,
        };
        let value = base + if c.synergy_partner != 0 { 12 } else { 0 };
        if value > best {
            best = value;
            slot = i as u32;
        }
    }
    slot
}
