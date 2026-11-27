//! repr_sqadv DIR BOARDS OUT (data agent 2026-11-27 05:35): the advice of the squeeze table DIR (blku --maskout, e.g. blk/sq8y) on each real
//! board of BOARDS (u64 little-endian). OUT gets one byte per board: the allowed moves in bits 0 to 3 (UMask::advise on the board as it is),
//! or 255 when the table gives no advice (an exit in repr_sqpol's sense). Used to find where sq8y's domain ends in real stack5 games.
use g2048::blku::UMask;
use g2048::board::Tables;
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let um = UMask::open(&a[1]);
    let bs: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let o: Vec<u8> = bs.par_iter().map(|&b| { let af: [u64; 4] = [0, 1, 2, 3].map(|d| t.mv(b, d).0); match um.advise(b, |d| af[d]) { Some(m) => (0..4).fold(0u8, |x, d| x | ((m[d] as u8) << d)), None => 255 } }).collect();
    println!("{} boards, {} without advice", o.len(), o.iter().filter(|&&x| x == 255).count()); std::fs::write(&a[3], o).unwrap();
}
