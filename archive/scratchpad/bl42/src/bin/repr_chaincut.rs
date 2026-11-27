//! repr_chaincut DIR (data agent 2026-11-24, round 4): the chained reach store of a closure, from repr_closurest's
//! CLOS_CHAIN dump (DIR/r{R}_L{L}_p{P}.bin, (u64 key, f32 weight), 16 hash parts). Per rule and level: the keys are merged,
//! and the boards needed for 99.9% and 99.99% of the level's own mass (Lean's per-level cut) and of the rule's whole mass
//! (one global cut) are counted from 1/256 log2 bins, interpolated inside the last bin.
const NB: usize = 256 * 72; // bins of -log2(w) + 8 (weights up to 256)
fn bin(w: f64) -> usize { (((-w.log2()) + 8.0) * 256.0).floor().max(0.0).min((NB - 1) as f64) as usize }
fn cut(h: &[(u64, f64)], f: f64) -> u64 { let tot: f64 = h.iter().map(|x| x.1).sum(); let mut acc = (0u64, 0f64);
    for &(c, m) in h { if acc.1 + m >= f * tot { return acc.0 + ((f * tot - acc.1) / m * c as f64).ceil() as u64; } acc.0 += c; acc.1 += m; } acc.0 }
fn main() {
    let d = std::env::args().nth(1).unwrap();
    for r in 0..2 { let mut hs: Vec<Vec<(u64, f64)>> = Vec::new(); let mut l = 0;
        while std::path::Path::new(&format!("{d}/r{r}_L{l}_p0.bin")).exists() { let mut h = vec![(0u64, 0f64); NB];
            for p in 0..16 { let raw = std::fs::read(format!("{d}/r{r}_L{l}_p{p}.bin")).unwrap();
                let mut v: Vec<(u64, f32)> = raw.chunks_exact(12).map(|c| (u64::from_le_bytes(c[0..8].try_into().unwrap()), f32::from_le_bytes(c[8..12].try_into().unwrap()))).collect(); drop(raw);
                v.sort_unstable_by_key(|x| x.0); let mut i = 0;
                while i < v.len() { let k = v[i].0; let mut w = 0f64; while i < v.len() && v[i].0 == k { w += v[i].1 as f64; i += 1; } let b = bin(w); h[b].0 += 1; h[b].1 += w; } }
            hs.push(h); l += 1; }
        let n: Vec<u64> = hs.iter().map(|h| h.iter().map(|x| x.0).sum()).collect(); let m: Vec<f64> = hs.iter().map(|h| h.iter().map(|x| x.1).sum()).collect();
        println!("rule r{r}: distinct keys by level {:?} (total {}), mass by level {:?}", n, n.iter().sum::<u64>(), m.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>());
        let mut all = vec![(0u64, 0f64); NB]; for h in &hs { for (i, x) in h.iter().enumerate() { all[i].0 += x.0; all[i].1 += x.1; } }
        for f in [0.999, 0.9999] { let per: Vec<u64> = hs.iter().map(|h| cut(h, f)).collect();
            println!("  {:.2}%: per-level cut {} {:?}; global cut {}", 100.0 * f, per.iter().sum::<u64>(), per, cut(&all, f)); } }
}
