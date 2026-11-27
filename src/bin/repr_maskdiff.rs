//! repr_maskdiff (data agent 2026-11-27 17:20, the sqX small store; coordinator's order, tech A's spec techA/sqx/sqx_store_spec.txt).
//! A table asked first (sqX) can be replaced by a small mask store when the next table (sq8y) gives the same set on most boards.
//!
//! repr_maskdiff cut DUMP.mask9 OTHER ARRS.bin G OUT
//!   DUMP.mask9 = 9-byte records (u64 canonical board, u8 mask) of the first table's rows on its reach (repr_closurem's mask dump
//!   through mask9s.py), sorted by board. OTHER = the next table's directory. ARRS.bin = u64 arrangements (tiles of 2^G and more on
//!   their cells, the least of the 8 turns), tech A's list of ring arrangements that games stand on.
//!   Writes two sorted 9-byte files for chainstore maskbuild:
//!     OUT.exact.mask9  every row whose set differs from what OTHER gives on the board (its set, or no advice): with this store in the
//!                      first table's place and OTHER next, the player gets the first table's set on every dumped board;
//!     OUT.spec.mask9   tech A's store: PART A rows on a listed arrangement; PART B rows that differ from OTHER, on a board of OTHER's
//!                      list, with tile sum 32768 or more or two 128s or two 256s.
//! repr_maskdiff check ARRS.bin G BOARDS.bin: how many of the u64 boards stand on a listed arrangement (a check of the turn convention).
use g2048::blkl::ge_mask;
use g2048::blku::{canon_arr, tile_sum, UMask};
use g2048::board::Tables;
use rayon::prelude::*;
use std::io::Write;
fn u64s(f: &str) -> Vec<u64> { std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "check" => { let arrs: std::collections::HashSet<u64> = u64s(&a[2]).into_iter().collect(); let g: usize = a[3].parse().unwrap(); let bs = u64s(&a[4]);
            assert!(arrs.iter().all(|&x| canon_arr(x) == x), "a listed arrangement is not the least of its 8 turns");
            let n = bs.iter().filter(|&&b| arrs.contains(&canon_arr(b & ge_mask(b, g)))).count();
            println!("check: {} arrangements, all the least of their turns; {n} of {} boards stand on a listed arrangement", arrs.len(), bs.len()); }
        "cut" => { let t = Tables::new(); let other = UMask::open(&a[3]); let arrs: std::collections::HashSet<u64> = u64s(&a[4]).into_iter().collect(); let g: usize = a[5].parse().unwrap();
            let raw = std::fs::read(&a[2]).unwrap(); assert!(raw.len() % 9 == 0); let n = raw.len() / 9;
            // per record: (exact, spec, class) with class bits: 1 on a listed arrangement, 2 differs, 4 OTHER advises, 8 in OTHER's list, 16 passes the filter
            let r: Vec<(bool, bool, u8)> = (0..n).into_par_iter().map(|i| { let q = &raw[9 * i..9 * i + 9]; let b = u64::from_le_bytes(q[0..8].try_into().unwrap()); let m = q[8];
                let m2 = other.advise(b, |d| t.mv(b, d).0).map_or(0u8, |v| (0..4).fold(0u8, |x, d| x | (v[d] as u8) << d));
                let listed = arrs.contains(&canon_arr(b & ge_mask(b, g))); let diff = m != m2; let inother = other.t.locate(b).is_some();
                let cnt = |e: u64| (0..16).filter(|&c| (b >> (4 * c)) & 15 == e).count(); let filt = tile_sum(b) >= 32768 || cnt(7) >= 2 || cnt(8) >= 2;
                (diff, listed || (diff && inother && filt), listed as u8 | (diff as u8) << 1 | ((m2 != 0) as u8) << 2 | (inother as u8) << 3 | (filt as u8) << 4) }).collect();
            for (k, name) in [(0usize, "exact"), (1, "spec")] { let mut o = std::io::BufWriter::new(std::fs::File::create(format!("{}.{name}.mask9", a[6])).unwrap()); let mut c = 0u64;
                for i in 0..n { if if k == 0 { r[i].0 } else { r[i].1 } { o.write_all(&raw[9 * i..9 * i + 9]).unwrap(); c += 1; } }
                println!("{name}: {c} of {n} rows, {:.3} MB at 4.48 bytes a board", c as f64 * 4.48e-6); }
            let cn = |f: &dyn Fn(u8) -> bool| r.iter().filter(|x| f(x.2)).count();
            println!("rows {n}: on a listed arrangement {}; differ from the next table {} (it advises another set {}, it has no advice {} of which {} outside its list); the same set {}",
                cn(&|c| c & 1 != 0), cn(&|c| c & 2 != 0), cn(&|c| c & 2 != 0 && c & 4 != 0), cn(&|c| c & 2 != 0 && c & 4 == 0), cn(&|c| c & 2 != 0 && c & 4 == 0 && c & 8 == 0), cn(&|c| c & 2 == 0));
            println!("differing rows on the next table's list {}: pass tech A's filter {}, do not {}; differing rows off its list and off the listed arrangements {}",
                cn(&|c| c & 2 != 0 && c & 8 != 0), cn(&|c| c & 2 != 0 && c & 8 != 0 && c & 16 != 0), cn(&|c| c & 2 != 0 && c & 8 != 0 && c & 16 == 0), cn(&|c| c & 2 != 0 && c & 8 == 0 && c & 1 == 0)); }
        _ => panic!("mode: cut or check") }
}
