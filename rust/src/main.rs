//! bench: name, latency ns, bulk ns. check: values to compare with Java. collisions: expected and actual collisions.
use hashpoc::{auto_random, gx, md5, murmur};
use std::hint::black_box;
use std::time::{Duration, Instant};

const ALGOS: [(&str, fn(i64) -> u64); 3] = [("gxhash", gx), ("murmur3", murmur), ("md5", md5)];

/// A number means that many simulated AUTO_RANDOM IDs; anything else is a file with one int64 per line.
fn load_ids(source: &str, shard_bits: &str) -> Vec<i64> {
    if let Ok(n) = source.parse::<u64>() {
        let bits: u32 = shard_bits.parse().expect("shard bits must be a number");
        assert!((1..=15).contains(&bits), "TiDB allows 1 to 15 shard bits");
        return (0..n).map(|i| auto_random(i, bits)).collect();
    }
    let text = std::fs::read_to_string(source).unwrap_or_else(|e| panic!("{source}: {e}"));
    text.lines().map(|l| l.trim().parse().unwrap_or_else(|_| panic!("not an int64: {l:?}"))).collect()
}

/// Median ns per hash. `run(rounds)` must do rounds * 1024 hashes.
fn measure(run: impl Fn(u32)) -> f64 {
    let time = |rounds: u32| {
        let t = Instant::now();
        run(rounds);
        t.elapsed()
    };
    let mut rounds = 1;
    while time(rounds) < Duration::from_millis(500) {
        rounds *= 2;
    }
    let mut ns: Vec<f64> = (0..9).map(|_| time(rounds).as_nanos() as f64 / (rounds as f64 * 1024.0)).collect();
    ns.sort_by(f64::total_cmp);
    ns[4]
}

fn bench(name: &str, ids: &[i64; 1024], f: impl Fn(i64) -> u64) {
    // Each hash is the input of the next, so the CPU cannot overlap them.
    let latency = measure(|rounds| {
        let mut x = black_box(ids[0]);
        for _ in 0..rounds as u64 * 1024 {
            x = f(x) as i64;
        }
        black_box(x);
    });
    let bulk = measure(|rounds| {
        for _ in 0..rounds {
            for &id in ids {
                black_box(f(black_box(id)));
            }
        }
    });
    println!("{name},{latency:.3},{bulk:.3}");
}

fn check(ids: &[i64], groups: u64) {
    for (name, f) in ALGOS {
        for id in [0, 1, -1, 42, i64::MAX, i64::MIN] {
            println!("{name} hash({id}) = {:016x}", f(id));
        }
        let mut counts = vec![0u64; groups as usize];
        let mut sum = 0u64;
        for (i, &id) in ids.iter().enumerate() {
            let h = f(id);
            sum = sum.wrapping_add(h.wrapping_mul(2 * i as u64 + 1));
            counts[(h % groups) as usize] += 1;
        }
        println!("{name} ids={} checksum={sum:016x}", ids.len());
        println!("{name} groups={groups} smallest={} largest={}", counts.iter().min().unwrap(), counts.iter().max().unwrap());
    }
}

/// Chance that n random b-bit hashes contain at least one collision (birthday formula).
fn collision_probability(n: f64, bits: i32) -> f64 {
    -(-n * (n - 1.0) / 2.0 / 2f64.powi(bits)).exp_m1()
}

/// How many of n random b-bit hashes are expected to repeat an earlier one.
fn expected_collisions(n: f64, bits: i32) -> f64 {
    let space = 2f64.powi(bits);
    let load = n / space;
    // The exact formula loses its precision when the load is tiny.
    if load < 1e-6 { n * (n - 1.0) / 2.0 / space } else { n + space * (-load).exp_m1() }
}

fn count_collisions(mut hashes: Vec<u64>) -> usize {
    let n = hashes.len();
    hashes.sort_unstable();
    hashes.dedup();
    n - hashes.len()
}

fn percent(p: f64) -> String {
    if p >= 1e-4 { format!("{:.2}%", p * 100.0) } else { format!("{:.1e}%", p * 100.0) }
}

fn collisions(ids: &[i64]) {
    let n = ids.len() as f64;
    println!("{:<9}{:>5}{:>13}{:>13}{:>9}{:>22}", "hash", "bits", "ids", "expected", "actual", "chance of at least 1");
    for (name, f) in ALGOS {
        for bits in [32, 64] {
            let h = ids.iter().map(|&i| f(i) & (u64::MAX >> (64 - bits))).collect();
            let want = expected_collisions(n, bits);
            let want = if want >= 1.0 { format!("{want:.0}") } else { format!("{want:.1e}") };
            println!("{name:<9}{bits:>5}{:>13}{want:>13}{:>9}{:>22}", ids.len(), count_collisions(h), percent(collision_probability(n, bits)));
        }
    }
    println!("\nChance of at least one collision, for any good hash:");
    println!("{:>15}{:>12}{:>12}{:>12}", "ids", "32-bit", "64-bit", "128-bit");
    for n in [1e4, 1e6, 1e7, 1e8, 5e8, 1e9, 1e10] {
        println!("{n:>15}{:>12}{:>12}{:>12}", percent(collision_probability(n, 32)), percent(collision_probability(n, 64)), percent(collision_probability(n, 128)));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["bench"] => {
            let ids: [i64; 1024] = std::array::from_fn(|i| auto_random(i as u64 * 1000, 5));
            bench("gxhash", &ids, gx);
            bench("murmur3", &ids, murmur);
            bench("md5", &ids, md5);
        }
        ["check", source, bits, groups] => check(&load_ids(source, bits), groups.parse().expect("groups must be a number")),
        ["collisions", source, bits] => collisions(&load_ids(source, bits)),
        _ => {
            eprintln!("usage: hashpoc bench | check COUNT_OR_FILE SHARD_BITS GROUPS | collisions COUNT_OR_FILE SHARD_BITS");
            std::process::exit(2);
        }
    }
}
