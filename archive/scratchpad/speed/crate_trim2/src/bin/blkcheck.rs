//! blkcheck DIR VALS: check a move-mask table (blk --maskout DIR) against the per-move values of a probe file written
//! by a solve WITHOUT --sym (blk --probe POOL VALS: board, value, the values of left, right, up, down, symmetry 0).
use g2048::{blkt::*, board::*};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let bm = BlkMask::open(&a[1]); let t = Tables::new(); let x = &bm.x;
    let (mut n, mut same, mut none_ok, mut bad) = (0u64, 0u64, 0u64, 0u64);
    for line in std::fs::read_to_string(&a[2]).unwrap().lines() { let p: Vec<&str> = line.split_whitespace().collect();
        let b = u64::from_str_radix(p[0], 16).unwrap(); let m: Vec<f32> = p[2..6].iter().map(|v| v.parse().unwrap()).collect(); assert!(p[6] == "0");
        let best = m.iter().cloned().fold(-1f32, f32::max); n += 1;
        let mut bb = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; bb |= (if e as usize >= x.g { X } else { e }) << (4 * i); }
        let recode = |y: u64| -> u64 { let mut o = 0u64; for i in 0..16 { let e = (y >> (4 * i)) & 15; o |= (if e as usize >= x.g { X } else { e }) << (4 * i); } o };
        let mut exp = [false; 4]; let (mut legal, mut inm) = (0, 0);
        for e in 0..4 { if m[e] < 0.0 { continue; } legal += 1; if m[e] < best - bm.eps { continue; } inm += 1;
            let ab = unsafe { x.mv(bb, e).0 }; for d in 0..4 { let z = t.mv(b, d).0; if z != b && recode(z) == recode(ab) { exp[d] = true; } } }
        let want = if best <= 0.0 || inm == legal { None } else { Some(exp) };
        let got = bm.advise(b, |d| t.mv(b, d).0);
        if want == got { same += 1; if want.is_none() { none_ok += 1; } } else { bad += 1; if bad <= 5 { println!("differs: {line} want {:?} got {:?}", want, got); } } }
    println!("{n} boards: {same} agree ({none_ok} of them with no advice), {bad} differ");
}
