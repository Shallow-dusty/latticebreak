//! Headless Native Monte Carlo QA & Benchmark CLI (`sim-cli`).
//! Runs full 8-minute (28,800 ticks) simulations using the exact `sim-core` logic.
//!
//! Usage:
//!   cargo run --release -p sim-cli -- smoke
//!   cargo run --release -p sim-cli -- sweep --runs 30 --profile skilled
//!   cargo run --release -p sim-cli -- replay-check

use sim_core::bot::BotProfile;
use sim_core::builds::ChassisId;
use sim_core::config::RUN_DURATION_TICKS;
use sim_core::protocol::{GamePhase, InputFrame};
use sim_core::world::World;
use std::env;
use std::time::Instant;

fn run_single(seed: u64, profile: BotProfile, max_ticks: u32) -> (GamePhase, u32, u32, u32, u32, u64) {
    let mut w = World::new(seed, ChassisId::Vectra01);
    w.bot_profile = profile;
    for _ in 0..max_ticks {
        w.step(InputFrame::default(), false);
        if w.phase == GamePhase::GameOver || w.phase == GamePhase::Victory {
            break;
        }
    }
    (w.phase, w.tick, w.level, w.score, w.chain.max_chain_record, w.state_checksum())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("smoke");

    match cmd {
        "smoke" => {
            let t0 = Instant::now();
            let (phase, ticks, lvl, score, max_chain, digest) =
                run_single(20261209, BotProfile::Skilled, RUN_DURATION_TICKS);
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            println!(
                "{{\"mode\":\"smoke\",\"phase\":\"{:?}\",\"ticks\":{},\"level\":{},\"score\":{},\"maxChain\":{},\"digest\":\"{:016x}\",\"elapsedMs\":{:.2}}}",
                phase, ticks, lvl, score, max_chain, digest, ms
            );
        }
        "replay-check" => {
            let a = run_single(424242, BotProfile::Balanced, 6000);
            let b = run_single(424242, BotProfile::Balanced, 6000);
            if a.5 != b.5 {
                eprintln!("DETERMINISM VIOLATION: {:016x} != {:016x}", a.5, b.5);
                std::process::exit(1);
            }
            println!(
                "{{\"mode\":\"replay-check\",\"ok\":true,\"ticks\":{},\"digest\":\"{:016x}\"}}",
                a.1, a.5
            );
        }
        "sweep" => {
            let mut runs: usize = 20;
            let mut profile = BotProfile::Skilled;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--runs" => {
                        if let Some(v) = args.get(i + 1) {
                            runs = v.parse().unwrap_or(20);
                            i += 1;
                        }
                    }
                    "--profile" => {
                        if let Some(v) = args.get(i + 1) {
                            profile = match v.as_str() {
                                "casual" => BotProfile::Casual,
                                "balanced" => BotProfile::Balanced,
                                _ => BotProfile::Skilled,
                            };
                            i += 1;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }

            let t0 = Instant::now();
            let mut wins = 0usize;
            let mut sum_ticks = 0u64;
            let mut sum_lvl = 0u64;
            let mut sum_chain = 0u64;
            for r in 0..runs {
                let (phase, ticks, lvl, _score, max_chain, _) =
                    run_single(1000 + r as u64, profile, RUN_DURATION_TICKS);
                if phase == GamePhase::Victory {
                    wins += 1;
                }
                sum_ticks += ticks as u64;
                sum_lvl += lvl as u64;
                sum_chain += max_chain as u64;
            }
            let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
            let win_rate = 100.0 * (wins as f64 / runs.max(1) as f64);
            println!(
                "{{\"mode\":\"sweep\",\"profile\":\"{:?}\",\"runs\":{},\"wins\":{},\"winRatePct\":{:.1},\"avgSurviveSec\":{:.1},\"avgLevel\":{:.1},\"avgMaxChain\":{:.1},\"elapsedMs\":{:.2}}}",
                profile,
                runs,
                wins,
                win_rate,
                (sum_ticks as f64 / runs.max(1) as f64) / 60.0,
                sum_lvl as f64 / runs.max(1) as f64,
                sum_chain as f64 / runs.max(1) as f64,
                elapsed_ms
            );
        }
        _ => {
            eprintln!("Unknown command: {cmd}. Use: smoke | sweep [--runs N --profile casual|balanced|skilled] | replay-check");
            std::process::exit(2);
        }
    }
}
