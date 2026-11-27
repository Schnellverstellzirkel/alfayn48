//! fillsurv (Lean agent, 2026-11-23): exact survival at the fill, a diagnostic. Reads lines "BOARD PLAYED_AFTERSTATE" (hex,
//! cell i at nibble i) and, for each horizon n of the list, prints the exact probability of being alive after n new tiles
//! for each legal move (src/survive.rs, best play for survival), and the time. Usage: fillsurv IN OUT N1,N2,...
use g2048::{board::*, survive::survival};
use std::io::Write;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ns: Vec<u32> = a[3].split(',').map(|x| x.parse().unwrap()).collect();
    let t = Tables::new(); let mut out = std::io::BufWriter::new(std::fs::File::create(&a[2]).unwrap());
    for l in std::fs::read_to_string(&a[1]).unwrap().lines() {
        let p: Vec<u64> = l.split_whitespace().map(|x| u64::from_str_radix(x, 16).unwrap()).collect(); let (b, pa) = (p[0], p[1]);
        let pd = (0..4).find(|&d| t.mv(b, d).0 == pa).map_or(9, |d| d);
        write!(out, "{:016x} {}", b, pd).unwrap();
        for &n in &ns { let t0 = std::time::Instant::now(); let mut v = [-1f32; 4];
            for d in 0..4 { let (x, _) = t.mv(b, d); if x != b { v[d] = survival(&t, x, n); } }
            write!(out, " | {} {:.6} {:.6} {:.6} {:.6} {:.3}", n, v[0], v[1], v[2], v[3], t0.elapsed().as_secs_f64()).unwrap(); }
        writeln!(out).unwrap(); out.flush().unwrap();
    }
}
