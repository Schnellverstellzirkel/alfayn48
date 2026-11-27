//! repr_chainb CUT.u64 OUT.u64 [SMIN] (data agent 2026-11-27 09:30, coordinator 09:20, option 1): the border of a stage store at the
//! tile sum SMIN (default 32640, where sq8y takes over from uni8q). For every board of CUT under SMIN, every legal move and every spawn
//! (2 or 4 on each empty cell) whose child has tile sum SMIN or more: the child, folded over the 8 turns (least), deduplicated.
//! These are the boards a chained re-solve values by the next table's exact value (blku --probe on sq8y).
use g2048::board::Tables;
use g2048::net::syms;
use rayon::prelude::*;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let smin: u64 = a.get(3).map_or(32640, |v| v.parse().unwrap());
    let cut: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let near: Vec<u64> = cut.iter().copied().filter(|&b| { let s = tsum(b); s < smin && s + 4 >= smin }).collect();
    let mut o: Vec<u64> = near.par_iter().flat_map_iter(|&b| { let t = &t; (0..4).filter_map(move |d| { let x = t.mv(b, d).0; if x == b { None } else { Some(x) } })
        .flat_map(move |x| (0..16).filter(move |&c| (x >> (4 * c)) & 15 == 0).flat_map(move |c| [1u64, 2].into_iter().map(move |v| x | v << (4 * c))))
        .filter(|&y| tsum(y) >= smin).map(|y| syms(y).into_iter().min().unwrap()) }).collect();
    o.par_sort_unstable(); o.dedup();
    println!("{} cut boards, {} within 4 of {smin}, {} distinct border boards", cut.len(), near.len(), o.len());
    std::fs::write(&a[2], o.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
}
