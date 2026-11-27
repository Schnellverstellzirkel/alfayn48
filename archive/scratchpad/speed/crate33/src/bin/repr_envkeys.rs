//! repr_envkeys ENVFILE TRACE...: experiment (data agent, 2026-11-21). Can a lookup that misses the envelope table be
//! answered without touching the file? Key of a board = the board with every cell under 2^g cleared, per layer. For g in
//! 7..=11: distinct keys over all records, and the share of the traces' misses whose key is absent from their layer.
use std::collections::HashSet;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let p = &a[1];
    let e = g2048::repr_env::EnvLazy::open(p).unwrap(); let v = g2048::repr_env::map_lazy(p); let n = v.len() / 9;
    let bd = |k: usize| u64::from_le_bytes(v[9 * k..9 * k + 8].try_into().unwrap());
    let key = |b: u64, g: u64| { let mut k = 0u64; for c in 0..16 { let x = (b >> (4 * c)) & 15; if x >= g { k |= x << (4 * c); } } k };
    let mut look: Vec<(u64, u64)> = Vec::new();
    for tr in &a[2..] { for &b in &g2048::repr_trace::read_any(tr) { if b == 0 { continue; } let s = g2048::net::tile_sum(b); if s >= e.s0 && e.get(b, s).is_none() { look.push((b, s)); } } }
    println!("{} misses in the traces", look.len());
    for g in (7..=11u64).rev() { let nl = e.st.len() - 1; let mut sets: Vec<HashSet<u64>> = vec![HashSet::new(); nl];
        for l in 0..nl { for k in e.st[l]..e.st[l + 1] { sets[l].insert(key(bd(k), g)); } }
        let tot: usize = sets.iter().map(|s| s.len()).sum();
        let f = look.iter().filter(|&&(b, s)| { let l = ((s - e.s0) / 2) as usize; l >= nl || !sets[l].contains(&key(b, g)) }).count();
        println!("g {g}: {tot} keys over {nl} layers ({:.1} MB at 8 bytes), {:.1}% of the misses filtered", tot as f64 * 8.0 / 1e6, 100.0 * f as f64 / look.len() as f64);
        let _ = n; if tot > 40_000_000 { break; } }
}
