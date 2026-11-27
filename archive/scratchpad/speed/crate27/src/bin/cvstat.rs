//! cvstat WEIGHTS POOL... (architecture agent, 2026-11-23): the relative spread sd / max(|mean|, 1) of f94's 64 lookups (tdalt.rs G2048_ALTCV)
//! on the afterstates of every legal move of the pool boards, and the gap between the best and second-best 1-ply move, by tile-sum band.
//! It sizes the kappa of G2048_LEAFCV: a penalty that moves choices has to be of the order of the move gaps.
use g2048::{board::*, net::{Net, W}};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::from_weights(W::load(&a[1]), "8x6"); let t = Tables::new();
    let np = net.pats.len(); let sh = net.sh; let w = net.w.as_ptr();
    let cv = |x: u64| -> f64 { let base = net.stage_base(x); let (mut s1, mut s2, mut n) = (0f64, 0f64, 0f64);
        for sy in g2048::net::syms(x) { for p in 0..np { let v = unsafe { *w.add(base + ((p << sh) | net.index(sy, p))) } as f64; s1 += v; s2 += v * v; n += 1.0; } }
        (s2 / n - (s1 / n).powi(2)).max(0.0).sqrt() / (s1 / n).abs().max(1.0) };
    for f in &a[2..] {
        let pool: Vec<u64> = std::fs::read(f).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let (mut cvs, mut gaps, mut dcv) = (Vec::new(), Vec::new(), Vec::new());
        for &b in &pool { let mut q: Vec<(f64, f64)> = Vec::new();
            for d in 0..4 { let (x, r) = t.mv(b, d); if x == b { continue; } let c = cv(x); cvs.push(c); q.push((r as f64 + net.v(x) as f64, c)); }
            if q.len() >= 2 { q.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap()); gaps.push(q[0].0 - q[1].0); dcv.push((q[0].1 - q[1].1).abs()); } }
        let pct = |v: &mut Vec<f64>, p: f64| { v.sort_by(|x, y| x.partial_cmp(y).unwrap()); v[((v.len() - 1) as f64 * p) as usize] };
        println!("{f}: {} boards | relative spread of afterstates: p10 {:.3} median {:.3} p90 {:.3} | |cv difference| best vs second: median {:.3} p90 {:.3} | 1-ply gap best vs second: p25 {:.0} median {:.0} p75 {:.0}",
            pool.len(), pct(&mut cvs, 0.1), pct(&mut cvs, 0.5), pct(&mut cvs, 0.9), pct(&mut dcv, 0.5), pct(&mut dcv, 0.9), pct(&mut gaps, 0.25), pct(&mut gaps, 0.5), pct(&mut gaps, 0.75));
    }
}
