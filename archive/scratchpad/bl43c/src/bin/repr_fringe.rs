//! repr_fringe TABLE CUTKEYS OUT (data agent 2026-11-25): the children a mask store needs to rebuild uni8q's eps set exactly.
//! For every board of CUTKEYS (sorted canonical u64) that the table locates: the moves of its eps set (the allowed moves where the
//! table advises, every legal move where it does not), and for each, every spawn child (2 and 4 on each empty cell, canonical).
//! A child that the table locates, that is not in CUTKEYS and whose afterstate is not won (target tile or dup cascade) is in the
//! fringe: a value the store must hold so that a decision at a cut board reads no 0 by absence. Writes the fringe (sorted u64).
use g2048::{blku::{UMask, doubled_t}, blkt::fsym, board::Tables};
use rayon::prelude::*;
fn canon(b: u64) -> u64 { (0..8).map(|s| fsym(b, s)).min().unwrap() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let um = UMask::open(&a[1]); let t = Tables::new(); let (dup, target) = (um.t.dup, um.t.target);
    let cut: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    assert!(cut.windows(2).all(|w| w[0] < w[1]), "CUTKEYS must be sorted");
    let t0 = std::time::Instant::now();
    let per: Vec<(Vec<u64>, [u64; 4])> = cut.par_chunks(1 << 16).map(|ch| { let mut f = Vec::new(); let mut c = [0u64; 4]; // decisions, children read, in the cut, fringe
        for &b in ch { if (0..16).any(|i| (b >> (4 * i)) & 15 == target) || (dup > 0 && doubled_t(b, dup, target)) || um.t.locate(b).is_none() { continue; }
            let legal: Vec<usize> = (0..4).filter(|&d| t.mv(b, d).0 != b).collect(); if legal.is_empty() { continue; } c[0] += 1;
            let moves: Vec<usize> = match um.advise(b, |d| t.mv(b, d).0) { Some(adv) => (0..4).filter(|&d| adv[d]).collect(), None => legal };
            for d in moves { let af = t.mv(b, d).0; if (0..16).any(|i| (af >> (4 * i)) & 15 == target) || (dup > 0 && doubled_t(af, dup, target)) { continue; }
                for i in 0..16 { if (af >> (4 * i)) & 15 != 0 { continue; } for tile in [1u64, 2] { let k = canon(af | tile << (4 * i)); c[1] += 1;
                    if cut.binary_search(&k).is_ok() { c[2] += 1; } else if um.t.locate(k).is_some() { c[3] += 1; f.push(k); } } } } }
        f.sort_unstable(); f.dedup(); (f, c) }).collect();
    let mut cnt = [0u64; 4]; let mut fr: Vec<u64> = Vec::new(); for (f, c) in per { for i in 0..4 { cnt[i] += c[i]; } fr.extend(f); } fr.par_sort_unstable(); fr.dedup();
    let mut o = Vec::with_capacity(8 * fr.len()); for k in &fr { o.extend_from_slice(&k.to_le_bytes()); } std::fs::write(&a[3], o).unwrap();
    println!("{} cut boards, {} decisions; {} child reads: {} in the cut, {} listed and not in the cut (out of the list or won: the rest); fringe {} distinct boards written to {}, {:.0} s",
        cut.len(), cnt[0], cnt[1], cnt[2], cnt[3], fr.len(), a[3], t0.elapsed().as_secs_f64());
}
