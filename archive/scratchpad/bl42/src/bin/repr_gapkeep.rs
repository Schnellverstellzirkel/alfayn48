// Reach-cut store size when the gap shift is applied only to low gaps.
// Input: a closure dump of (u64 board, f64 weight) records (repr_closurep CLOS_DUMP).
// A board at level L (G = 8 - L) with no gap among levels 1..G-1 is kept at level L.
// A board whose lowest missing level j is kept-unshifted by the rule is also kept at level L.
// Any other board drops every tile above j by one and goes to level L + 1. A gapped board at level 5 is dropped (as in Lean's chain).
// Rules: plain (keep all at level 0), chain (shift every gap), abs k (keep if j >= k), rel d (keep if j >= G - d).
// For each rule: the store at 99.9% and 99.99%, cut per level at that share of the level's mass (Lean's reachkeep) and cut globally.
use g2048::blkt::fsym;
fn canon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
fn gap(b: u64, g: u64) -> Option<u64> { let mut p = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= 1 && e < g { p |= 1 << e; } } (1..g).find(|&j| p >> j & 1 == 0) }
fn shift(b: u64, j: u64) -> u64 { let mut o = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; o |= (if e > j { e - 1 } else { e }) << (4 * i); } o }
#[derive(Clone, Copy)]
enum Rule { Plain, Chain, Abs(u64), Rel(u64) }
fn name(r: Rule) -> String { match r { Rule::Plain => "plain".into(), Rule::Chain => "chain".into(), Rule::Abs(k) => format!("keep j>={k}"), Rule::Rel(d) => format!("keep j>=G-{d}") } }
fn cut(w: &mut Vec<f64>, f: f64) -> usize { w.sort_unstable_by(|a, b| b.partial_cmp(a).unwrap()); let tot: f64 = w.iter().sum(); let mut cs = 0.0;
    for (i, x) in w.iter().enumerate() { cs += x; if cs >= f * tot { return i + 1; } } w.len() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let raw = std::fs::read(&a[1]).unwrap(); let rec: Vec<(u64, f64)> = raw.chunks_exact(16).map(|r| (u64::from_le_bytes(r[0..8].try_into().unwrap()), f64::from_le_bytes(r[8..16].try_into().unwrap()))).collect(); drop(raw);
    let total: f64 = rec.iter().map(|x| x.1).sum(); println!("{} records, {total:.4} visits a game", rec.len());
    let rules = [Rule::Plain, Rule::Chain, Rule::Abs(7), Rule::Abs(6), Rule::Abs(5), Rule::Abs(4), Rule::Rel(1), Rule::Rel(2), Rule::Rel(3)];
    for &r in &rules {
        let mut lv: Vec<Vec<(u64, f64)>> = vec![Vec::new(); 6]; let mut dropped = 0.0; let mut raw_gap_mass = [0.0f64; 6];
        for &(b0, w) in &rec { let mut b = b0;
            if let Rule::Plain = r { lv[0].push((canon(b), w)); continue; }
            for l in 0..6u64 { let g = 8 - l;
                match gap(b, g) { None => { lv[l as usize].push((canon(b), w)); break; }
                    Some(j) => { let keep = match r { Rule::Abs(k) => j >= k, Rule::Rel(d) => j + d >= g, _ => false };
                        if keep { lv[l as usize].push((canon(b), w)); raw_gap_mass[l as usize] += w; break; }
                        if l == 5 { dropped += w; break; } b = shift(b, j); } } } }
        let mut ws: Vec<Vec<f64>> = Vec::new();
        for v in lv.iter_mut() { v.sort_unstable_by_key(|x| x.0); let mut o: Vec<f64> = Vec::new(); let mut last = u64::MAX;
            for &(k, w) in v.iter() { if k == last { *o.last_mut().unwrap() += w; } else { o.push(w); last = k; } } ws.push(o); v.clear(); v.shrink_to_fit(); }
        let kept: f64 = ws.iter().map(|v| v.iter().sum::<f64>()).sum();
        let distinct: Vec<usize> = ws.iter().map(|v| v.len()).collect();
        println!("\n{}: kept mass {kept:.4}, dropped at level 5 {dropped:.5}, gapped boards stored unshifted {:.4} ({:.2}% of kept); distinct keys by level {:?}, total {}",
            name(r), raw_gap_mass.iter().sum::<f64>(), 100.0 * raw_gap_mass.iter().sum::<f64>() / kept, distinct, distinct.iter().sum::<usize>());
        for f in [0.999, 0.9999] {
            let per: Vec<usize> = ws.iter().map(|v| { let mut c = v.clone(); if c.is_empty() { 0 } else { cut(&mut c, f) } }).collect();
            let mut all: Vec<f64> = ws.iter().flatten().copied().collect(); let g = cut(&mut all, f);
            println!("  {:.2}%: per-level cut {} boards {:?}; global cut {} boards", 100.0 * f, per.iter().sum::<usize>(), per, g); }
    }
}
