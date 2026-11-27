//! repr_framesize G LIST SMIN SCAP HCAP (data agent 2026-11-25): the cost of an exact blku solve of a frame, without solving it.
//! LIST: u64 arrangements (tiles of 2^G and more; any turn), deduplicated by canon_arr. One regime (G from 0), u16 values.
//! Prints the states, the largest tile-sum slice, the peak value memory of blku's solve loop (afterstates and state values
//! at s, state values at s+2 and s+4: 2 sl(s) + sl(s+2) + sl(s+4), 2 bytes a state) and the solve time at 2e7 states a second.
use g2048::blku::{Uni, canon_arr};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let g: usize = a[1].parse().unwrap();
    let (smin, scap, hcap): (u64, u64, usize) = (a[3].parse().unwrap(), a[4].parse().unwrap(), a[5].parse().unwrap());
    let mut arrs: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap()))
        .map(|b| canon_arr((0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e as usize >= g { e << (4 * i) } else { 0 } }).sum())).collect();
    arrs.sort_unstable(); arrs.dedup();
    let pairs: Vec<(usize, u64)> = arrs.iter().map(|&x| (0, x)).collect();
    let mut t = Uni::new_multi(&[(0, g)], &[hcap], 15, &pairs); t.scap = scap; let nf = t.fams.len();
    let smax = t.fams.iter().map(|f| f.cs + 2 * hcap.min(f.x.hmax) as u64).max().unwrap().min(scap);
    let sl = |s: u64| -> u64 { (0..nf).filter_map(|f| t.layer(f, s).map(|h| (t.fams[f].x.len(h) * t.fams[f].nl) as u64)).sum() };
    let states: u64 = (smin..=smax).step_by(2).map(|s| sl(s)).sum();
    let (mut big, mut peak, mut ps, mut p3) = (0u64, 0u64, 0u64, 0u64);
    for s in (smin..=smax).step_by(2) { let x = sl(s); big = big.max(x); let (y, z) = (sl(s + 2), sl(s + 4)); let p = 2 * x + y + z; if p > peak { peak = p; ps = s; } p3 = p3.max((x + y + z).max(2 * x + y)); }
    println!("G {g}, {} arrangements in {nf} families, tile sums {smin} to {smax}: {states} states ({:.2e}); largest slice {:.2} GB; peak value memory {:.2} GB at tile sum {ps} ({:.2} GB if s+4 is freed after the afterstate pass); {:.1} h at 2e7 states a second",
        arrs.len(), states as f64, big as f64 * 2e-9, peak as f64 * 2e-9, p3 as f64 * 2e-9, states as f64 / 2e7 / 3600.0);
}
