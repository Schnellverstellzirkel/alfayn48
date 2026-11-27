//! vmoves NET ARCH BOARDS OUT (networks agent 2026-11-22): for each board b (u64 in BOARDS) and each move d, writes
//! b, d, the reward r and the leaf value V(x) of the afterstate x (f32 as f64), or d = 255 rows for illegal moves skipped.
use g2048::{board::*, net::{Net, W}};
use std::io::Write;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    // G2048_VMLOAD=T,T,..: only these tables (the others read zeros; the caller answers for the boards)
    let net = match std::env::var("G2048_VMLOAD") { Ok(s) => { let tl: Vec<usize> = s.split(',').map(|x| x.parse().unwrap()).collect();
        let pats = g2048::net::patterns(&a[2]); let n = pats.len() << (4 * pats[0].len()); Net::from_weights(W::load_tables(&a[1], n, &tl), &a[2]) }
        Err(_) => Net::load(&a[1], &a[2]) }; let t = Tables::new();
    let bs: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let mut w = std::io::BufWriter::new(std::fs::File::create(&a[4]).unwrap());
    for &b in &bs { for d in 0..4 { let (x, r) = t.mv(b, d); if x == b { continue; }
        writeln!(w, "{} {} {} {} {}", b, d, r, net.v(x), x).unwrap(); } }
    eprintln!("vmoves: {} boards", bs.len());
}
