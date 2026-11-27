//! archcal (architecture agent, 2026-11-26): calibration of a network's value on uni6x's window, for the Lean agent.
//!   archcal trace WEIGHTS ARCH UMASKDIR OUT.bin LO HI -- TRACE.tr [TRACE.tr ...]
//! TRACE.tr is a --tracex trace (b0 x0 b1 x1 ... bT xT b_last 0 per game) with TRACE.out next to it ('1' first when won).
//! For every traced board b with LO <= tile sum < HI where the table UMASKDIR advises, and every legal move d of b, one
//! 24-byte record: u64 afterstate y, u32 game (over all traces in order), f32 V(y) of the network, u8 class (0 inside the
//! list, 1 list exit, 2 cap exit, 3 target or doubled target, the classes of exitvis census), u8 played (y is the game's
//! afterstate), u8 won, u8 d, u32 tile sum of b.
//!   archcal value WEIGHTS ARCH IN.u64 OUT.f32
//! V of every board of IN, in order. The table rule comes from the environment (G2048_SUMSPLIT, G2048_TIGHT, G2048_TMAP).
use g2048::{blku::{doubled_t, rel3, tile_sum, UMask}, board::Tables, net::Net};
use rayon::prelude::*;
use std::io::Write;
fn hastile(b: u64, v: u64) -> bool { (0..16).any(|i| (b >> (4 * i)) & 15 == v) }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[2], &a[3]);
    if a[1] == "value" {
        let raw = std::fs::read(&a[4]).unwrap(); let b: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let t0 = std::time::Instant::now(); let v: Vec<f32> = b.par_iter().map(|&x| net.v(x)).collect(); let dt = t0.elapsed().as_secs_f64();
        std::fs::write(&a[5], v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        eprintln!("archcal value: {} boards in {:.2} s, {:.1} ns a board on {} threads", b.len(), dt, dt * 1e9 / b.len().max(1) as f64, rayon::current_num_threads()); return;
    }
    assert!(a[1] == "trace", "archcal trace|value");
    let rel = std::env::var("G2048_ARCHREL3").is_ok();
    let u = UMask::open(&a[4]); let t = Tables::new(); let (lo, hi): (u64, u64) = (a[6].parse().unwrap(), a[7].parse().unwrap());
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[5]).unwrap()); let mut g0 = 0u32; let (mut nrec, mut nb) = (0u64, 0u64);
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        assert!(won.len() >= gs.len(), "{tr}: {} games, {} out lines", gs.len(), won.len());
        let recs: Vec<Vec<u8>> = gs.par_iter().enumerate().map(|(gi, g)| { let mut r = Vec::new(); let n = g.len() / 2;
            for k in 0..n { let (b, x) = (g[2 * k], g[2 * k + 1]);
                // networks agent 2026-11-26: with G2048_ARCHREL3 the table is read through blku::rel3 as the live --umaskrel layer
                // (tile sum 16384 and more, a tile of 2^14 on the board): window, advice and class on the relabelled board bt and
                // afterstate yt; the record keeps the real afterstate y and the relabelled tile sum. Without it bt = b and yt = y.
                let bt = if rel { if tile_sum(b) < 16384 || !(0..16).any(|i| (b >> (4 * i)) & 15 >= 14) { continue; } match rel3(b) { Some(b3) => b3, None => continue } } else { b };
                let s = tile_sum(bt); if s < lo || s >= hi { continue; }
                if u.advise(bt, |d| t.mv(bt, d).0).is_none() { continue; } let reg = u.t.reg_of(s);
                for d in 0..4 { let y = t.mv(b, d).0; if y == b { continue; } let yt = if rel { t.mv(bt, d).0 } else { y };
                    let c: u8 = if hastile(yt, u.t.target) || (u.t.dup > 0 && doubled_t(yt, u.t.dup, u.t.target)) { 3 } else { match u.t.find(yt, reg) { None => 1, Some((f2, _, _)) => if u.t.layer(f2, s).is_none() { 2 } else { 0 } } };
                    r.extend(y.to_le_bytes()); r.extend((g0 + gi as u32).to_le_bytes()); r.extend(net.v(y).to_le_bytes()); r.extend([c, (y == x) as u8, won[gi] as u8, d as u8]); r.extend((s as u32).to_le_bytes()); } }
            r }).collect();
        for r in &recs { nrec += r.len() as u64 / 24; o.write_all(r).unwrap(); } nb += gs.len() as u64; g0 += gs.len() as u32;
        eprintln!("archcal trace: {tr}: {} games, {nrec} records so far", gs.len()); }
    eprintln!("archcal trace: {nb} games, {nrec} records");
}
