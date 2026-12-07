// SPDX-License-Identifier: AGPL-3.0-or-later

// A measurement does plain arithmetic on its own samples and stops on a bad
// argument, so those lints are off here only.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::integer_division
)]

//! Measures proving one transfer at T1 on this machine: a private ETH send built
//! through the core's API, proved `runs` times with fresh entropy (each proof
//! verified, as every proof the core returns is), then the median, the p99
//! (nearest rank) and the process's peak resident memory.
//!
//!     cargo run --release --example prove_bench -- [runs]

use std::time::{Duration, Instant};

use shielded_pool_core::keys::{Keys, Phrase};
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::pay;
use shielded_pool_core::pool::Pool;
use shielded_pool_core::scan::{Event, Paid, View};
use shielded_pool_core::transfer::{build, plan, prove, Action, Intent, Speed};

fn keys(words: &str) -> Keys {
    Keys::from_seed(&Phrase::parse(words).unwrap().seed("").unwrap(), 0).unwrap()
}

/// A line of /proc's text, or None off Linux.
fn proc_line(file: &str, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(file).ok()?;
    let line = text.lines().find(|l| l.starts_with(key))?;
    Some(line.split_once(':')?.1.trim().to_string())
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

fn main() {
    let runs: usize = std::env::args().nth(1).map_or(10, |a| a.parse().expect("runs"));
    assert!(runs > 0, "runs must be positive");
    let args: Vec<String> = std::env::args().collect();
    println!("command: cargo run --release --example prove_bench -- {runs}  ({})", args.join(" "));
    let cpu = proc_line("/proc/cpuinfo", "model name").unwrap_or_else(|| "unknown CPU".into());
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mem = proc_line("/proc/meminfo", "MemTotal").unwrap_or_else(|| "unknown".into());
    let pinned = std::env::var("NONOS_PROVER_THREADS").unwrap_or_else(|_| "all".into());
    println!(
        "hardware: {cpu}, {threads} threads (prover: {pinned}), {mem} RAM, {}",
        std::env::consts::ARCH
    );

    let alice = keys(
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon \
         abandon about",
    );
    let bob = keys("legal winner thank year wave sausage worth useful legal winner thank yellow");
    let p = pay(&alice.address().unwrap(), &ETH, 100_000_000).unwrap();
    let event = Event::Paid(Paid { index: 0, cm: p.cm, asset: ETH, payment: p.payment });
    let view = View::recover(&alice, [event]).unwrap();
    let to = bob.address().unwrap();
    // The one note is pending, so the bench spends it in the transfer that
    // inserts it: the statement and its cost are those of any transfer.
    let send = Action::Send { to, units: 1_000 };
    let intent = Intent { asset: ETH, action: send, relay: 10, tip: 0, speed: Speed::Fast };
    let planned = plan(&view, &intent).unwrap();
    let pool = Pool { chain_id: 1, address: [0x5e; 20] };

    let mut times = Vec::with_capacity(runs);
    let mut size = 0;
    for i in 0..runs {
        let built = build(&alice, &view, &planned, pool, [0x70; 20]).unwrap();
        let start = Instant::now();
        let proved = prove(built, &|_| {}).unwrap();
        let took = start.elapsed();
        size = proved.proof.len();
        println!("run {:>3}: {:>8.1} ms", i + 1, ms(took));
        times.push(took);
    }
    times.sort();
    let median =
        if runs % 2 == 1 { times[runs / 2] } else { (times[runs / 2 - 1] + times[runs / 2]) / 2 };
    let p99 = times[(runs * 99).div_ceil(100) - 1];
    let peak = proc_line("/proc/self/status", "VmHWM").unwrap_or_else(|| "unavailable".into());
    println!("proof: {size} bytes, T1, prove and self-verify per run");
    println!(
        "median {:.1} ms, p99 {:.1} ms, min {:.1} ms, max {:.1} ms over {runs} runs; \
         peak RSS {peak}",
        ms(median),
        ms(p99),
        ms(times[0]),
        ms(times[runs - 1])
    );
}
