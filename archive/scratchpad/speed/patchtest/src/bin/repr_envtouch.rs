//! repr_envtouch ENVFILE TRACE...: the resident memory of the on-demand envelope reader (src/repr_env.rs) under the
//! lookups of real games. Every board of the traces with a tile sum in the table's range is looked up (an upper bound
//! on the player's lookups, which skip boards that a frame holds). After each trace: lookups, hits, and the resident
//! size of the mapping from /proc/self/smaps (data agent, 2026-11-21).
fn env_rss(path: &str) -> f64 { let s = std::fs::read_to_string("/proc/self/smaps").unwrap(); let (mut on, mut r) = (false, 0u64);
    for l in s.lines() { if l.contains('-') && l.split_whitespace().count() >= 5 && !l.ends_with(" kB") { on = l.ends_with(path); }
        else if on && l.starts_with("Rss:") { r += l.split_whitespace().nth(1).unwrap().parse::<u64>().unwrap(); } } r as f64 / 1024.0 }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let p = &a[1];
    let e = g2048::repr_env::EnvLazy::open(p).expect("no matching sidecar");
    let (mut n, mut h) = (0u64, 0u64); let t = std::time::Instant::now(); let mut pages = std::collections::HashSet::new();
    for tr in &a[2..] { let w = g2048::repr_trace::read_any(tr);
        for &b in &w { if b == 0 || b == u64::MAX { continue; } let s = g2048::net::tile_sum(b); if s < e.s0 { continue; }
            n += 1; if e.get(b, s).is_some() { h += 1; }
            if let Some((r0, r1)) = e.range(b, s) { for pg in (9 * r0) / 4096..=(9 * r1 - 1) / 4096 { pages.insert(pg); } } }
        println!("{tr}: {n} lookups, {h} in the table, {} preads, {} distinct pages read ({:.1} MB), mapping resident {:.1} MB, {:.2} us per lookup", e.reads.load(std::sync::atomic::Ordering::Relaxed), pages.len(), pages.len() as f64 * 4096.0 / 1048576.0, env_rss(p), t.elapsed().as_secs_f64() * 1e6 / n.max(1) as f64); }
}
