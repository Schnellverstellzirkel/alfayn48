//! Tests and measurements of the static function in src/sf.rs.
//!
//!   sftest main [n=20000000] [shard_keys=8388608] [threads=0] [filecheck=all|N]
//!   sftest small
//!   sftest exc [n=10000000]
//!   sftest factor <n> <shard_keys> <factor>...
//!
//! Temporary files go to $SF_DIR (default: the session scratchpad).

#[path = "../sf.rs"]
mod sf;

use sf::{ExcBuilder, ExcSf, Sf, SfBuilder, SfConfig};
use std::path::PathBuf;
use std::time::Instant;

const DEFAULT_DIR: &str =
    "/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r3_sf";

fn dir() -> PathBuf {
    PathBuf::from(std::env::var("SF_DIR").unwrap_or_else(|_| DEFAULT_DIR.to_string()))
}

/// Test generator, independent of the mixer of sf.rs (murmur3 finalizer).
#[inline(always)]
fn fmix(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^ (x >> 33)
}

/// Key number i. Distinct for distinct i because fmix is a bijection.
#[inline(always)]
fn key(i: u64) -> u64 {
    fmix(i.wrapping_add(0x1234_5678_9abc_def1))
}

#[inline(always)]
fn val(k: u64) -> u8 {
    ((fmix(k ^ 0x5555_aaaa_0f0f_f0f0) >> 17) & 3) as u8
}

fn vm_kb(field: &str) -> u64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    for line in s.lines() {
        if line.starts_with(field) {
            return line.split_whitespace().nth(1).and_then(|x| x.parse().ok()).unwrap_or(0);
        }
    }
    0
}

/// CPU time of the whole process (all threads) in seconds, from /proc/self/stat.
fn proc_cpu_secs() -> f64 {
    let s = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let rest = s.rsplit(')').next().unwrap_or("");
    let f: Vec<&str> = rest.split_whitespace().collect();
    // After the command name: state is field 0, utime is field 11, stime is field 12.
    let t = |i: usize| f.get(i).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
    (t(11) + t(12)) / 100.0
}

/// Time this thread has spent on a CPU, in nanoseconds (it excludes the time
/// the thread waits because another process holds the core).
fn thread_cpu_ns() -> f64 {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    s.split_whitespace().next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0)
}

fn threads_used(cfg_threads: usize) -> usize {
    if cfg_threads > 0 {
        cfg_threads
    } else {
        rayon::current_num_threads()
    }
}

fn cmd_main(args: &[String]) {
    let n: u64 = args.get(0).map(|s| s.parse::<f64>().unwrap() as u64).unwrap_or(20_000_000);
    let shard_keys: u64 = args.get(1).map(|s| s.parse::<f64>().unwrap() as u64).unwrap_or(sf::DEFAULT_SHARD_KEYS);
    let threads: usize = args.get(2).map(|s| s.parse().unwrap()).unwrap_or(0);
    let filecheck: u64 = match args.get(3).map(|s| s.as_str()) {
        None | Some("all") => n,
        Some(s) => s.parse::<f64>().unwrap() as u64,
    };
    let d = dir();
    let out = d.join(format!("main_{}.sf", n));
    let mut cfg = SfConfig::with_shard_keys(2, n, shard_keys);
    cfg.threads = threads;
    let nthreads = threads_used(threads);
    println!("main: n={} shards={} threads={}", n, cfg.nshards, nthreads);

    let t0 = Instant::now();
    let mut b = SfBuilder::new(&d.join("tmp"), cfg).unwrap();
    let mut chunk: Vec<(u64, u8)> = Vec::with_capacity(1 << 16);
    for i in 0..n {
        let k = key(i);
        chunk.push((k, val(k)));
        if chunk.len() == 1 << 16 {
            b.push(&chunk).unwrap();
            chunk.clear();
        }
    }
    b.push(&chunk).unwrap();
    drop(chunk);
    let t_push = t0.elapsed().as_secs_f64();
    let cpu_push = proc_cpu_secs();
    let st = b.finish(&out).unwrap();
    let t_all = t0.elapsed().as_secs_f64();
    let cpu_finish = proc_cpu_secs() - cpu_push;
    let hwm = vm_kb("VmHWM:");
    println!(
        "build: push {:.2} s ({:.1} M keys/s, 1 thread, includes key generation), finish {:.2} s",
        t_push,
        n as f64 / t_push / 1e6,
        st.finish_secs
    );
    println!(
        "build: finish speed {:.2} M keys/s per thread ({} threads), whole build {:.2} M keys/s wall",
        n as f64 / st.finish_secs / nthreads as f64 / 1e6,
        nthreads,
        n as f64 / t_all / 1e6
    );
    println!(
        "build: finish used {:.2} s of CPU over all threads: {:.2} M keys per CPU second, {:.0} ns of CPU per key; push used {:.2} s of CPU",
        cpu_finish,
        n as f64 / cpu_finish / 1e6,
        cpu_finish * 1e9 / n as f64,
        cpu_push
    );
    println!(
        "space: {} bytes, {:.4} bits/key in the file, {:.4} bits/key in the cell arrays",
        st.bytes, st.bits_per_key, st.array_bits_per_key
    );
    println!(
        "shards: {} max keys {} failed attempts {} duplicates removed {}",
        st.nshards, st.max_shard_keys, st.failed_attempts, st.duplicates_removed
    );
    println!("peak memory of the build (VmHWM): {:.1} MB", hwm as f64 / 1024.0);
    assert_eq!(st.keys, n);
    assert_eq!(std::fs::metadata(&out).unwrap().len(), st.bytes);

    // Correctness through the file (three positioned reads per key).
    let mut s = Sf::open(&out).unwrap();
    assert_eq!(s.total_keys(), n);
    let t = Instant::now();
    let c0 = thread_cpu_ns();
    let mut bad = 0u64;
    let step = (n / filecheck.max(1)).max(1);
    let mut checked = 0u64;
    let mut i = 0;
    while i < n {
        let k = key(i);
        bad += (s.get(k) != val(k)) as u64;
        checked += 1;
        i += step;
    }
    let dt = t.elapsed().as_secs_f64();
    println!(
        "file reader: {} keys checked, {} wrong, {:.0} ns/query wall, {:.0} ns/query of CPU",
        checked,
        bad,
        dt * 1e9 / checked.max(1) as f64,
        (thread_cpu_ns() - c0) / checked.max(1) as f64
    );
    assert_eq!(bad, 0);

    // Correctness in memory, every key.
    s.load().unwrap();
    let t = Instant::now();
    let mut bad = 0u64;
    for i in 0..n {
        let k = key(i);
        bad += (s.get(k) != val(k)) as u64;
    }
    println!("memory reader: {} keys checked, {} wrong, {:.2} s", n, bad, t.elapsed().as_secs_f64());
    assert_eq!(bad, 0);

    // Query speed, image in memory, one thread, random keys of the set.
    let q: usize = 1 << 22;
    let mut qs: Vec<u64> = Vec::with_capacity(q);
    let mut x = 0x9999u64;
    for _ in 0..q {
        x = fmix(x.wrapping_add(0x1357_9bdf_2468_ace1));
        qs.push(key(((x as u128 * n as u128) >> 64) as u64));
    }
    let expect: Vec<u8> = qs.iter().map(|&k| val(k)).collect();
    // Each figure is (wall, CPU) nanoseconds per query, best of 7 rounds.
    let mut best1 = (f64::MAX, f64::MAX);
    let mut best16 = (f64::MAX, f64::MAX);
    let mut bestc = (f64::MAX, f64::MAX);
    let mut outv = vec![0u8; q];
    let upd = |b: &mut (f64, f64), t: Instant, c: f64| {
        b.0 = b.0.min(t.elapsed().as_secs_f64() * 1e9 / q as f64);
        b.1 = b.1.min((thread_cpu_ns() - c) / q as f64);
    };
    for _ in 0..7 {
        let (t, c) = (Instant::now(), thread_cpu_ns());
        let mut acc = 0u64;
        for &k in &qs {
            acc += s.get(k) as u64;
        }
        std::hint::black_box(acc);
        upd(&mut best1, t, c);
        let (t, c) = (Instant::now(), thread_cpu_ns());
        s.get_batch(&qs, &mut outv);
        upd(&mut best16, t, c);
        assert!(outv == expect);
        // Dependent chain: the next key depends on the answer, so queries cannot overlap.
        let (t, c) = (Instant::now(), thread_cpu_ns());
        let mut k = qs[0];
        let mut acc = 0u64;
        for i in 0..q {
            let v = s.get(k) as u64;
            acc += v;
            k = qs[(i + 1) % q].wrapping_add(v).wrapping_sub(expect[i] as u64);
        }
        std::hint::black_box(acc);
        upd(&mut bestc, t, c);
    }
    // Keys outside the set: any answer is allowed, the time is the same work.
    let absent: Vec<u64> = (0..q as u64).map(|i| fmix(i ^ 0xdead_beef_0000_0000) | 1).collect();
    let t = Instant::now();
    s.get_batch(&absent, &mut outv);
    let ns_abs = t.elapsed().as_secs_f64() * 1e9 / q as f64;
    let mut hist = [0u64; 4];
    for &v in &outv {
        hist[v as usize] += 1;
    }
    println!(
        "query, image in memory ({:.1} MB), {} random keys of the set, 1 thread:",
        s.len_bytes() as f64 / 1048576.0,
        q
    );
    println!("  one at a time, independent: {:.1} ns/query wall, {:.1} ns/query of CPU", best1.0, best1.1);
    println!("  one at a time, each key depends on the last answer: {:.1} ns/query wall, {:.1} of CPU", bestc.0, bestc.1);
    println!("  batch of 16 with prefetch: {:.1} ns/query wall, {:.1} of CPU", best16.0, best16.1);
    println!("  batch of 16, keys outside the set: {:.1} ns/query wall (one round), answers {:?}", ns_abs, hist);
    if std::env::var("SF_KEEP").is_err() {
        let _ = std::fs::remove_file(&out);
    }
}

fn build_and_check(name: &str, keys: &[u64], cfg: SfConfig) -> sf::BuildStats {
    let d = dir();
    let out = d.join(format!("{}.sf", name));
    let mut b = SfBuilder::new(&d.join("tmp"), cfg).unwrap();
    let pairs: Vec<(u64, u8)> = keys.iter().map(|&k| (k, val(k))).collect();
    for c in pairs.chunks(777) {
        b.push(c).unwrap();
    }
    let st = b.finish(&out).unwrap();
    let mut s = Sf::open(&out).unwrap();
    let bad_file = keys.iter().step_by((keys.len() / 100_000).max(1)).filter(|&&k| s.get(k) != val(k)).count();
    s.load().unwrap();
    let bad_mem = keys.iter().filter(|&&k| s.get(k) != val(k)).count();
    let mut outv = vec![0u8; keys.len()];
    s.get_batch(keys, &mut outv);
    let bad_batch = keys.iter().zip(&outv).filter(|(&k, &v)| v != val(k)).count();
    // A key outside the set must not crash.
    let mut acc = 0u64;
    for i in 0..10_000u64 {
        acc += s.get(fmix(i) ^ 0x77) as u64;
    }
    std::hint::black_box(acc);
    println!(
        "{}: keys {} shards {} file {} bytes, {:.3} bits/key in the file, {:.3} in the arrays, failed attempts {}, wrong: file {} memory {} batch {}",
        name, st.keys, st.nshards, st.bytes, st.bits_per_key, st.array_bits_per_key, st.failed_attempts, bad_file, bad_mem, bad_batch
    );
    assert_eq!(st.keys as usize, keys.len());
    assert_eq!(bad_file + bad_mem + bad_batch, 0);
    let _ = std::fs::remove_file(&out);
    st
}

fn cmd_small() {
    // 1,000 keys, default configuration (4 shards).
    let keys: Vec<u64> = (0..1000).map(key).collect();
    build_and_check("small_1000", &keys, SfConfig::new(2, 1000));
    // 1,000 keys with many seeds: count how often a shard needs a retry.
    let mut failed = 0;
    let mut bits = 0.0;
    let rounds = 200;
    for r in 0..rounds {
        let keys: Vec<u64> = (0..1000).map(|i| key(i + 1_000_000 * (r + 1))).collect();
        let d = dir();
        let out = d.join("small_rep.sf");
        let mut b = SfBuilder::new(&d.join("tmp"), SfConfig::new(2, 1000)).unwrap();
        let pairs: Vec<(u64, u8)> = keys.iter().map(|&k| (k, val(k))).collect();
        b.push(&pairs).unwrap();
        let st = b.finish(&out).unwrap();
        failed += st.failed_attempts;
        bits += st.bits_per_key;
        let s = Sf::open_in_memory(&out).unwrap();
        assert!(keys.iter().all(|&k| s.get(k) == val(k)));
        let _ = std::fs::remove_file(&out);
    }
    println!(
        "small_1000 x {}: all read back right, {} failed attempts over {} shard builds, mean {:.3} bits/key",
        rounds,
        failed,
        rounds * 4,
        bits / rounds as f64
    );
    // Empty shards: 20 keys in 64 shards, 3 keys in 4 shards, and no key at all.
    let keys: Vec<u64> = (0..20).map(key).collect();
    let mut cfg = SfConfig::new(2, 20);
    cfg.nshards = 64;
    build_and_check("empty_shards_20_in_64", &keys, cfg);
    let keys: Vec<u64> = (0..3).map(key).collect();
    build_and_check("three_keys", &keys, SfConfig::new(2, 3));
    build_and_check("no_key", &[], SfConfig::new(2, 0));
    // 1-bit cells.
    let keys: Vec<u64> = (0..300_000).map(key).collect();
    {
        let d = dir();
        let out = d.join("onebit.sf");
        let mut b = SfBuilder::for_keys(&d.join("tmp"), 1, keys.len() as u64).unwrap();
        let pairs: Vec<(u64, u8)> = keys.iter().map(|&k| (k, val(k) & 1)).collect();
        b.push(&pairs).unwrap();
        let st = b.finish(&out).unwrap();
        let s = Sf::open_in_memory(&out).unwrap();
        let bad = keys.iter().filter(|&&k| s.get(k) != val(k) & 1).count();
        println!("onebit_300000: {:.3} bits/key, wrong {}", st.bits_per_key, bad);
        assert_eq!(bad, 0);
        let _ = std::fs::remove_file(&out);
    }
    // Structured keys: consecutive integers, and multiples of 2^20.
    let keys: Vec<u64> = (0..2_000_000u64).collect();
    build_and_check("sequential_2e6", &keys, SfConfig::new(2, 2_000_000));
    let keys: Vec<u64> = (0..2_000_000u64).map(|i| i << 20).collect();
    build_and_check("multiples_of_2^20_2e6", &keys, SfConfig::new(2, 2_000_000));
    // Duplicates: the same pair pushed twice is accepted, two values for one key is an error.
    {
        let d = dir();
        let out = d.join("dup.sf");
        let mut b = SfBuilder::for_keys(&d.join("tmp"), 2, 1000).unwrap();
        let mut pairs: Vec<(u64, u8)> = (0..1000).map(|i| (key(i), val(key(i)))).collect();
        pairs.push(pairs[5]);
        pairs.push(pairs[77]);
        b.push(&pairs).unwrap();
        let st = b.finish(&out).unwrap();
        let s = Sf::open_in_memory(&out).unwrap();
        assert!(pairs.iter().all(|&(k, v)| s.get(k) == v));
        println!("duplicates: keys {} duplicates removed {} failed attempts {}", st.keys, st.duplicates_removed, st.failed_attempts);
        let mut b = SfBuilder::for_keys(&d.join("tmp"), 2, 1000).unwrap();
        pairs.push((pairs[9].0, pairs[9].1 ^ 1));
        b.push(&pairs).unwrap();
        let r = b.finish(&out);
        println!("conflicting duplicate: {}", match r {
            Err(e) => format!("error as expected: {}", e),
            Ok(_) => "NOT DETECTED".to_string(),
        });
        let _ = std::fs::remove_file(&out);
    }
    // Fingerprint mode (filter): no false negative, false positive rate near 2^-bits.
    {
        let d = dir();
        let out = d.join("fp.sf");
        let keys: Vec<u64> = (0..500_000).map(key).collect();
        let mut cfg = SfConfig::new(5, keys.len() as u64);
        cfg.fingerprint = true;
        let mut b = SfBuilder::new(&d.join("tmp"), cfg).unwrap();
        b.push_keys(&keys).unwrap();
        let st = b.finish(&out).unwrap();
        let s = Sf::open_in_memory(&out).unwrap();
        let miss = keys.iter().filter(|&&k| !s.contains(k)).count();
        let fp = (0..1_000_000u64).filter(|&i| s.contains(key(i + 10_000_000))).count();
        println!(
            "fingerprint 5 bits, 500000 keys: {:.3} bits/key, false negatives {}, false positive rate {:.5} (2^-5 = 0.03125)",
            st.bits_per_key,
            miss,
            fp as f64 / 1e6
        );
        assert_eq!(miss, 0);
        let _ = std::fs::remove_file(&out);
    }
}

#[inline(always)]
fn is_exception(k: u64, rate: f64) -> bool {
    ((fmix(k ^ 0x0bad_cafe_1111_2222) >> 11) as f64) < rate * (1u64 << 53) as f64
}

fn cmd_exc(args: &[String]) {
    let n: u64 = args.get(0).map(|s| s.parse::<f64>().unwrap() as u64).unwrap_or(10_000_000);
    let d = dir();
    println!("exception mode, n={} keys, threads={}", n, rayon::current_num_threads());
    for &rate in &[0.05f64, 0.10, 0.20] {
        let out = d.join("exc.sfx");
        let t0 = Instant::now();
        let mut b = ExcBuilder::new(&d.join("tmp"), n, (n as f64 * rate) as u64).unwrap();
        let mut chunk: Vec<(u64, u8, bool)> = Vec::with_capacity(1 << 16);
        for i in 0..n {
            let k = key(i);
            chunk.push((k, val(k), !is_exception(k, rate)));
            if chunk.len() == 1 << 16 {
                b.push(&chunk).unwrap();
                chunk.clear();
            }
        }
        b.push(&chunk).unwrap();
        let st = b.finish(&out).unwrap();
        let secs = t0.elapsed().as_secs_f64();
        let mut s = ExcSf::open(&out).unwrap();
        // A sample through the file, then every key in memory.
        let mut bad = 0u64;
        for i in (0..n).step_by((n / 200_000).max(1) as usize) {
            let k = key(i);
            let want = if is_exception(k, rate) { Some(val(k)) } else { None };
            bad += (s.lookup(k) != want) as u64;
        }
        s.load().unwrap();
        for i in 0..n {
            let k = key(i);
            let want = if is_exception(k, rate) { Some(val(k)) } else { None };
            bad += (s.lookup(k) != want) as u64;
            // get_with with a predictor that is right when the flag says so
            bad += (s.get_with(k, || val(k)) != val(k)) as u64;
        }
        println!(
            "  exception rate {:.4} (target {:.2}): {} exceptions, {:.4} bits/key total = {:.4} (1-bit function over all keys) + {:.4} ({:.4} bits per exception), model 1.125 + 2.25 e = {:.4}, wrong {}, {:.1} s",
            st.exceptions as f64 / n as f64,
            rate,
            st.exceptions,
            st.bits_per_key,
            st.flag.bytes as f64 * 8.0 / n as f64,
            st.exc.bytes as f64 * 8.0 / n as f64,
            st.exc.bits_per_key,
            1.125 + 2.25 * st.exceptions as f64 / n as f64,
            bad,
            secs
        );
        assert_eq!(bad, 0);
        assert_eq!(std::fs::metadata(&out).unwrap().len(), st.bytes);
        let _ = std::fs::remove_file(&out);
    }
}

/// Smaller arrays than the rule of the paper: how many attempts fail.
fn cmd_factor(args: &[String]) {
    let n: u64 = args[0].parse::<f64>().unwrap() as u64;
    let shard_keys: u64 = args[1].parse::<f64>().unwrap() as u64;
    let d = dir();
    for f in &args[2..] {
        let factor: f64 = f.parse().unwrap();
        let out = d.join("factor.sf");
        let mut cfg = SfConfig::with_shard_keys(2, n, shard_keys);
        cfg.size_factor = factor;
        let nsh = cfg.nshards;
        let mut b = SfBuilder::new(&d.join("tmp"), cfg).unwrap();
        let mut chunk: Vec<(u64, u8)> = Vec::with_capacity(1 << 16);
        for i in 0..n {
            let k = key(i + 7_000_000_000);
            chunk.push((k, val(k)));
            if chunk.len() == 1 << 16 {
                b.push(&chunk).unwrap();
                chunk.clear();
            }
        }
        b.push(&chunk).unwrap();
        match b.finish(&out) {
            Ok(st) => println!(
                "factor {:.3}: {} shards of about {} keys, failed attempts {}, {:.4} bits/key, finish {:.1} s",
                factor,
                nsh,
                n / nsh as u64,
                st.failed_attempts,
                st.bits_per_key,
                st.finish_secs
            ),
            Err(e) => println!("factor {:.3}: error {}", factor, e),
        }
        let _ = std::fs::remove_file(&out);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::fs::create_dir_all(dir()).unwrap();
    match args.get(0).map(|s| s.as_str()) {
        Some("main") => cmd_main(&args[1..]),
        Some("small") => cmd_small(),
        Some("exc") => cmd_exc(&args[1..]),
        Some("factor") => cmd_factor(&args[1..]),
        _ => eprintln!("usage: sftest main|small|exc|factor ..."),
    }
}
