//! lamtune NET BOARDS D1 D2 CPROB OUT (architecture agent, 2026-11-22, THEORY 9.64's tuning rule for G2048_MAXLAM): for each board
//! of BOARDS (u64 boards to move), the search value at D1 plies and at D2 plies (the plain best at the root; G2048_MAXLAM acts inside),
//! written to OUT as text lines "board sum v1 v2" (v = nan for a dead board). One L per process (G2048_MAXLAM is read once).
use g2048::net::Net;
use g2048::search::Search;
use g2048::board::Tables;
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], "8x6");
    let t = Tables::new();
    let bs: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let (d1, d2): (u32, u32) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let cp: f32 = a[5].parse().unwrap();
    let t0 = std::time::Instant::now();
    let out: Vec<String> = bs.par_iter().map(|&b| {
        let mut s = Search::new(&net, &t); s.cprob = cp;
        let v1 = s.state_v(b, d1, d1 - 1).unwrap_or(f32::NAN);
        let v2 = s.state_v(b, d2, d2 - 1).unwrap_or(f32::NAN);
        let sum: u32 = (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u32 << e } }).sum();
        format!("{b:016x} {sum} {v1} {v2}")
    }).collect();
    std::fs::write(&a[6], out.join("\n") + "\n").unwrap();
    eprintln!("lamtune: {} boards, {:.1} s", bs.len(), t0.elapsed().as_secs_f64());
}
