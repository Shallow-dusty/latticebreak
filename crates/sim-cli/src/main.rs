//! Native deterministic replay and seeded balance sweeps.
use sim_core::{
    bot::BotProfile,
    builds::ChassisId,
    config::RUN_DURATION_TICKS,
    protocol::{GamePhase, InputFrame},
    world::World,
};
use std::env;

#[derive(Debug, PartialEq, Eq)]
struct Run {
    phase: GamePhase,
    ticks: u32,
    level: u32,
    score: u32,
    max_chain: u32,
    digest: u64,
    non_finite: bool,
}

fn run_single(seed: u64, profile: BotProfile, max_ticks: u32) -> Run {
    let mut w = World::new(seed, ChassisId::Vectra01);
    w.bot_profile = profile;
    w.disable_visuals();
    let mut non_finite = false;
    // Allow real combat to reach 8:00 even when a large cascade incurs hitstop.
    for _ in 0..max_ticks * 2 {
        w.step(InputFrame::default(), false);
        non_finite |= ![
            w.player_x,
            w.player_y,
            w.xp,
            w.multiplier,
            w.hud.boss_hp_frac,
            w.hud.boss_shield_frac,
            w.hud.lattice_max_strain,
        ]
        .iter()
        .all(|v| v.is_finite());
        non_finite |= !w.combat_state_is_finite();
        if non_finite
            || w.tick >= max_ticks
            || matches!(w.phase, GamePhase::GameOver | GamePhase::Victory)
        {
            break;
        }
    }
    Run {
        phase: w.phase,
        ticks: w.tick,
        level: w.level,
        score: w.score,
        max_chain: w.chain.max_chain_record,
        digest: w.state_checksum(),
        non_finite,
    }
}

fn sweep(profile: BotProfile, runs: usize, assert_balance: bool) -> bool {
    let mut wins = 0;
    let mut ticks = 0_u64;
    let mut level = 0_u64;
    let mut chain = 0_u64;
    let mut non_finite = 0;
    for r in 0..runs {
        let run = run_single(1000 + r as u64, profile, RUN_DURATION_TICKS);
        wins += usize::from(run.phase == GamePhase::Victory);
        ticks += u64::from(run.ticks);
        level += u64::from(run.level);
        chain += u64::from(run.max_chain);
        non_finite += usize::from(run.non_finite);
    }
    let denom = runs as f64;
    let win_rate = 100.0 * wins as f64 / denom;
    let survival = ticks as f64 / (60.0 * denom);
    let avg_level = level as f64 / denom;
    let avg_chain = chain as f64 / denom;
    let corridor = match profile {
        BotProfile::Casual => survival >= 150.0 && win_rate <= 30.0,
        BotProfile::Balanced => (35.0..=70.0).contains(&win_rate) && avg_level >= 14.0,
        BotProfile::Skilled => win_rate >= 75.0 && avg_chain >= 30.0,
        BotProfile::Off => false,
    };
    let pass = non_finite == 0 && (!assert_balance || corridor);
    println!("{{\"mode\":\"sweep\",\"profile\":\"{profile:?}\",\"runs\":{runs},\"wins\":{wins},\"winRatePct\":{win_rate:.1},\"avgSurviveSec\":{survival:.1},\"avgLevel\":{avg_level:.2},\"avgMaxChain\":{avg_chain:.2},\"nonFiniteRuns\":{non_finite},\"assertBalance\":{assert_balance},\"pass\":{pass}}}");
    pass
}

fn usage() -> ! {
    eprintln!("Use: smoke | replay-check | sweep [--runs N] [--profile casual|balanced|skilled|all] [--assert-balance]");
    std::process::exit(2)
}

fn main() {
    let mut args = env::args().skip(1);
    match args.next().as_deref().unwrap_or("smoke") {
        "smoke" => println!(
            "{:?}",
            run_single(20261209, BotProfile::Skilled, RUN_DURATION_TICKS)
        ),
        "replay-check" => {
            let a = run_single(424242, BotProfile::Balanced, 6000);
            let b = run_single(424242, BotProfile::Balanced, 6000);
            if a != b || a.non_finite {
                eprintln!("DETERMINISM VIOLATION: {a:?} != {b:?}");
                std::process::exit(1);
            }
            println!(
                "{{\"mode\":\"replay-check\",\"ok\":true,\"ticks\":{},\"digest\":\"{:016x}\"}}",
                a.ticks, a.digest
            );
        }
        "sweep" => {
            let mut runs = 20;
            let mut profiles: &[BotProfile] = &[BotProfile::Skilled];
            let mut assert_balance = false;
            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "--runs" => {
                        runs = args
                            .next()
                            .and_then(|s| s.parse().ok())
                            .filter(|&n| n > 0)
                            .unwrap_or_else(|| usage())
                    }
                    "--profile" => {
                        profiles = match args.next().as_deref() {
                            Some("casual") => &[BotProfile::Casual],
                            Some("balanced") => &[BotProfile::Balanced],
                            Some("skilled") => &[BotProfile::Skilled],
                            Some("all") => &[
                                BotProfile::Casual,
                                BotProfile::Balanced,
                                BotProfile::Skilled,
                            ],
                            _ => usage(),
                        }
                    }
                    "--assert-balance" => assert_balance = true,
                    _ => usage(),
                }
            }
            let mut pass = true;
            for &profile in profiles {
                pass &= sweep(profile, runs, assert_balance);
            }
            if !pass {
                std::process::exit(1);
            }
        }
        _ => usage(),
    }
}
