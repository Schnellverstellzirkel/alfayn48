//! netv WEIGHTS NET IN OUT (networks agent 2026-11-26): the network value V(b) of every board of IN (u64 little-endian, an
//! afterstate each) written to OUT as f32 little-endian, in the same order. The table rule comes from the environment
//! (G2048_SUMSPLIT, G2048_TIGHT, G2048_TMAP) as in play. For calibration maps from V to exact win values.
use g2048::net::Net;
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    assert!(a.len() == 5, "netv WEIGHTS NET IN OUT");
    let net = Net::load(&a[1], &a[2]);
    let raw = std::fs::read(&a[3]).expect("IN");
    let bs: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let vs: Vec<f32> = bs.par_iter().map(|&b| net.v(b)).collect();
    let mut o = Vec::with_capacity(4 * vs.len()); for v in &vs { o.extend_from_slice(&v.to_le_bytes()); }
    std::fs::write(&a[4], o).expect("OUT");
    eprintln!("netv: {} boards", vs.len());
}
