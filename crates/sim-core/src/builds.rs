//! Declarative Build Registry: 3 Chassis x 5 Weapons x 15 Modules x 8 Resonance Evolutions.
//! Single source of truth mirrored by the TypeScript In-Game Resonance Codex.

use crate::protocol::UpgradeChoice;
use crate::rng::Rng;

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChassisId {
    Vectra01 = 0,     // Balanced: 4 HP, standard snap & absorb
    AetherVortex = 1, // Gravity Tether: drags nearby shards into comet wake
    GlassEdge = 2,    // Glass Cannon: 2 HP, +35% chain/graze radius, 2x Overclock gain
}

impl ChassisId {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::AetherVortex,
            2 => Self::GlassEdge,
            _ => Self::Vectra01,
        }
    }
}

/// Stable IDs shared with `web/src/ui/upgradeOverlay.ts` for Codex icons & descriptions.
/// Weapons: 1..=5, Modules: 101..=115, Resonance Evolutions: 201..=208.
pub const CONTRACT_TIME: u32 = 301;
pub const CONTRACT_MIRROR: u32 = 302;
pub const CONTRACT_WELL: u32 = 303;
pub const CONTRACT_GLASS: u32 = 304;
pub(crate) const CONTRACT_IDS: [u32; 4] = [CONTRACT_TIME, CONTRACT_MIRROR, CONTRACT_WELL, CONTRACT_GLASS];

pub const WPN_PRISM_LANCE: u32 = 1;
pub const WPN_ORBIT_SAW: u32 = 2;
pub const WPN_ARC_WHIP: u32 = 3;
pub const WPN_PULSE_MORTAR: u32 = 4;
pub const WPN_FLAK_SCATTER: u32 = 5;

pub const MOD_REFRACTOR_SPLIT: u32 = 101;
pub const MOD_GRAVITY_TETHER: u32 = 102;
pub const MOD_STATIC_OVERLOAD: u32 = 103;
pub const MOD_IMPLOSION_CORE: u32 = 104;
pub const MOD_KINETIC_REBOUND: u32 = 105;
pub const MOD_CHRONO_FRACTURE: u32 = 106;
pub const MOD_SIPHON_BANE: u32 = 107;
pub const MOD_MIRROR_AEGIS: u32 = 108;
pub const MOD_SNAP_CAPACITOR: u32 = 109;
pub const MOD_CHAIN_AMPLIFIER: u32 = 110;
pub const MOD_SHARD_PRISM_MAG: u32 = 111;
pub const MOD_OVERCLOCK_DRIVE: u32 = 112;
pub const MOD_PIERCE_LENS: u32 = 113;
pub const MOD_VELOCITY_COIL: u32 = 114;
pub const MOD_VORTEX_WAKE: u32 = 115;

pub const EVO_KALEIDOSCOPE_RAY: u32 = 201;    // Prism Lance + Refractor Split
pub const EVO_EVENT_HORIZON: u32 = 202;       // Orbit Saw + Gravity Tether
pub const EVO_TESLA_LATTICE: u32 = 203;       // Arc Whip + Static Overload
pub const EVO_SINGULARITY_COLLAPSE: u32 = 204;// Pulse Mortar + Implosion Core
pub const EVO_RICOCHET_STORM: u32 = 205;      // Flak Scatter + Kinetic Rebound
pub const EVO_BULLET_TIME_RIPPLE: u32 = 206;  // Snap Capacitor + Chrono Fracture
pub const EVO_SUPERCRITICAL_HALO: u32 = 207;  // Overclock Drive + Siphon Bane
pub const EVO_AEGIS_NOVA: u32 = 208;          // Mirror Aegis + Chain Amplifier

#[derive(Clone, Copy, Debug)]
pub struct EvolutionRecipe {
    pub evolution_id: u32,
    pub item_a: u32,
    pub item_b: u32,
    pub min_rank: u8,
}

pub const EVOLUTION_RECIPES: [EvolutionRecipe; 8] = [
    EvolutionRecipe { evolution_id: EVO_KALEIDOSCOPE_RAY, item_a: WPN_PRISM_LANCE, item_b: MOD_REFRACTOR_SPLIT, min_rank: 2 },
    EvolutionRecipe { evolution_id: EVO_EVENT_HORIZON, item_a: WPN_ORBIT_SAW, item_b: MOD_GRAVITY_TETHER, min_rank: 2 },
    EvolutionRecipe { evolution_id: EVO_TESLA_LATTICE, item_a: WPN_ARC_WHIP, item_b: MOD_STATIC_OVERLOAD, min_rank: 2 },
    EvolutionRecipe { evolution_id: EVO_SINGULARITY_COLLAPSE, item_a: WPN_PULSE_MORTAR, item_b: MOD_IMPLOSION_CORE, min_rank: 2 },
    EvolutionRecipe { evolution_id: EVO_RICOCHET_STORM, item_a: WPN_FLAK_SCATTER, item_b: MOD_KINETIC_REBOUND, min_rank: 2 },
    EvolutionRecipe { evolution_id: EVO_BULLET_TIME_RIPPLE, item_a: MOD_SNAP_CAPACITOR, item_b: MOD_CHRONO_FRACTURE, min_rank: 2 },
    EvolutionRecipe { evolution_id: EVO_SUPERCRITICAL_HALO, item_a: MOD_OVERCLOCK_DRIVE, item_b: MOD_SIPHON_BANE, min_rank: 2 },
    EvolutionRecipe { evolution_id: EVO_AEGIS_NOVA, item_a: MOD_MIRROR_AEGIS, item_b: MOD_CHAIN_AMPLIFIER, min_rank: 2 },
];

pub const ALL_UPGRADE_POOL: [u32; 20] = [
    WPN_PRISM_LANCE, WPN_ORBIT_SAW, WPN_ARC_WHIP, WPN_PULSE_MORTAR, WPN_FLAK_SCATTER,
    MOD_REFRACTOR_SPLIT, MOD_GRAVITY_TETHER, MOD_STATIC_OVERLOAD, MOD_IMPLOSION_CORE,
    MOD_KINETIC_REBOUND, MOD_CHRONO_FRACTURE, MOD_SIPHON_BANE, MOD_MIRROR_AEGIS,
    MOD_SNAP_CAPACITOR, MOD_CHAIN_AMPLIFIER, MOD_SHARD_PRISM_MAG, MOD_OVERCLOCK_DRIVE,
    MOD_PIERCE_LENS, MOD_VELOCITY_COIL, MOD_VORTEX_WAKE,
];

/// Compact flat player build state (no HashMap -> zero allocation, O(1) lookup).
#[derive(Clone, Debug)]
pub struct Loadout {
    pub chassis: ChassisId,
    pub weapon_ranks: [u8; 5],    // index 0..4 -> WPN 1..5
    pub module_ranks: [u8; 15],   // index 0..14 -> MOD 101..115
    pub evolutions_mask: u16,     // bit 0..7 -> EVO 201..208
}

impl Loadout {
    pub fn new(chassis: ChassisId) -> Self {
        let mut s = Self {
            chassis,
            weapon_ranks: [0; 5],
            module_ranks: [0; 15],
            evolutions_mask: 0,
        };
        // Chassis express different movement economics; all start with Rank-1 Prism Lance.
        s.weapon_ranks[0] = 1;
        s
    }

    pub fn rank_of(&self, item_id: u32) -> u8 {
        if (1..=5).contains(&item_id) {
            self.weapon_ranks[(item_id - 1) as usize]
        } else if (101..=115).contains(&item_id) {
            self.module_ranks[(item_id - 101) as usize]
        } else if (201..=208).contains(&item_id) {
            let bit = 1u16 << (item_id - 201);
            if self.evolutions_mask & bit != 0 { 1 } else { 0 }
        } else {
            0
        }
    }

    pub fn has_evolution(&self, evo_id: u32) -> bool {
        self.rank_of(evo_id) > 0
    }

    pub fn apply_upgrade(&mut self, item_id: u32) {
        if (1..=5).contains(&item_id) {
            let slot = &mut self.weapon_ranks[(item_id - 1) as usize];
            *slot = (*slot + 1).min(5);
        } else if (101..=115).contains(&item_id) {
            let slot = &mut self.module_ranks[(item_id - 101) as usize];
            *slot = (*slot + 1).min(5);
        } else if (201..=208).contains(&item_id) {
            self.evolutions_mask |= 1u16 << (item_id - 201);
        }
    }

    /// Derived stat helpers used by simulation systems.
    pub fn snap_radius(&self) -> f32 {
        let base = crate::config::CHAIN_SNAP_RADIUS;
        let mod_bonus = 1.0 + 0.14 * self.rank_of(MOD_CHAIN_AMPLIFIER) as f32;
        let chassis_bonus = if self.chassis == ChassisId::GlassEdge { 1.35 } else { 1.0 };
        base * mod_bonus * chassis_bonus
    }

    pub fn chain_hop_radius(&self) -> f32 {
        let base = crate::config::CHAIN_HOP_RADIUS;
        let mod_bonus = 1.0 + 0.12 * self.rank_of(MOD_CHAIN_AMPLIFIER) as f32
            + 0.08 * self.rank_of(MOD_STATIC_OVERLOAD) as f32;
        let chassis_bonus = if self.chassis == ChassisId::GlassEdge {
            1.35
        } else {
            1.0
        };
        base * mod_bonus * chassis_bonus
    }

    pub fn graze_radius(&self) -> f32 {
        crate::config::PLAYER_GRAZE_R
            * if self.chassis == ChassisId::GlassEdge {
                1.35
            } else {
                1.0
            }
    }

    pub fn gain_scale(&self) -> f32 {
        (1.0 + 0.20 * self.rank_of(MOD_OVERCLOCK_DRIVE) as f32)
            * if self.chassis == ChassisId::GlassEdge {
                2.0
            } else {
                1.0
            }
    }

    pub fn snap_cooldown_ticks(&self) -> u32 {
        (crate::config::PLAYER_SNAP_COOLDOWN as f32
            * (1.0 - 0.10 * self.rank_of(MOD_SNAP_CAPACITOR) as f32))
            .round() as u32
    }

    pub fn absorb_radius(&self) -> f32 {
        crate::config::PLAYER_ABSORB_R * (1.0 + 0.18 * self.rank_of(MOD_SHARD_PRISM_MAG) as f32)
    }

    pub fn tether_radius(&self) -> f32 {
        let rank = self.rank_of(MOD_GRAVITY_TETHER);
        if rank > 0 {
            140.0 + 20.0 * rank as f32
        } else if self.chassis == ChassisId::AetherVortex {
            160.0
        } else {
            0.0
        }
    }

    pub fn chain_damage(&self, level: u32, multiplier: f32) -> f32 {
        42.0 * self.damage_multiplier(level)
            * (1.0 + 0.03 * multiplier)
            * (1.0
                + 0.15 * self.rank_of(MOD_STATIC_OVERLOAD) as f32
                + 0.10 * self.rank_of(MOD_SIPHON_BANE) as f32)
    }

    pub fn damage_multiplier(&self, level: u32) -> f32 {
        // Rank scaling stays meaningful late without letting one high-level bolt erase a boss.
        let base_scale = (1.0 + 0.28 * (level.saturating_sub(1) as f32)).powf(1.50);
        let evo_count = self.evolutions_mask.count_ones();
        let evo_mult = 1.35f32.powi(evo_count.min(3) as i32);
        base_scale * evo_mult
    }

    /// Rolls 3 deterministic upgrade choices, prioritizing unlocked Resonance Evolutions
    /// and annotating `synergy_partner` so the UI Codex highlights live combos!
    pub fn roll_choices(&self, rng: &mut Rng) -> [UpgradeChoice; 3] {
        self.roll_choices_for_mode(rng, false)
    }

    pub(crate) fn roll_choices_for_mode(&self, rng: &mut Rng, zero_gun: bool) -> [UpgradeChoice; 3] {
        let mut out = [UpgradeChoice::default(); 3];
        let mut count = 0usize;

        // 1. Check if any Resonance Evolution is ready to offer!
        for rec in &EVOLUTION_RECIPES {
            if count >= 3 {
                break;
            }
            if (!zero_gun || rec.item_a > 5)
                && !self.has_evolution(rec.evolution_id)
                && self.rank_of(rec.item_a) >= rec.min_rank
                && self.rank_of(rec.item_b) >= rec.min_rank
            {
                out[count] = UpgradeChoice {
                    item_id: rec.evolution_id,
                    kind: 2,
                    next_rank: 1,
                    synergy_partner: rec.item_a,
                    evolution_id: rec.evolution_id,
                };
                count += 1;
            }
        }

        // 2. Fill remaining slots from non-maxed weapons/modules without duplicates
        let mut attempts = 0;
        while count < 3 && attempts < 64 {
            attempts += 1;
            let cand = ALL_UPGRADE_POOL[rng.range_usize(ALL_UPGRADE_POOL.len())];
            if self.rank_of(cand) >= 5 || (zero_gun && matches!(cand,
                1..=5 | MOD_REFRACTOR_SPLIT | MOD_KINETIC_REBOUND | MOD_PIERCE_LENS | MOD_VELOCITY_COIL
            )) {
                continue;
            }
            if out[..count].iter().any(|c| c.item_id == cand) {
                continue;
            }
            let (partner, evo) = if zero_gun { self.find_physics_synergy_hint(cand) } else { self.find_synergy_hint(cand) };
            out[count] = UpgradeChoice {
                item_id: cand,
                kind: if cand <= 5 { 0 } else { 1 },
                next_rank: (self.rank_of(cand) + 1) as u32,
                synergy_partner: partner,
                evolution_id: evo,
            };
            count += 1;
        }
        out
    }

    fn find_physics_synergy_hint(&self, item_id: u32) -> (u32, u32) {
        let (partner, evolution) = self.find_synergy_hint(item_id);
        if (1..=5).contains(&partner) { (0, 0) } else { (partner, evolution) }
    }

    fn find_synergy_hint(&self, item_id: u32) -> (u32, u32) {
        for rec in &EVOLUTION_RECIPES {
            if self.has_evolution(rec.evolution_id) {
                continue;
            }
            if rec.item_a == item_id && self.rank_of(rec.item_b) > 0 {
                return (rec.item_b, rec.evolution_id);
            }
            if rec.item_b == item_id && self.rank_of(rec.item_a) > 0 {
                return (rec.item_a, rec.evolution_id);
            }
        }
        (0, 0)
    }
}
