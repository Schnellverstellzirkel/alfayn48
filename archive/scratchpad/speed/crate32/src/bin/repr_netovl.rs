//! repr_netovl (data agent): network overlays, see src/repr_netovl.rs.
//!   repr_netovl diff BASE FULL OUT.ovl [VIA.ovl]   write the overlay of FULL against BASE; VIA: the overlay of the
//!                                         network FULL was made from (an offset of an offset net)
//!   repr_netovl check BASE OVL FULL       base + overlay against FULL, bit for bit, in file order and in folded order
//!   repr_netovl make BASE OVL OUT         write base + overlay as a full weight file
//!   repr_netovl info OVL
use g2048::repr_netovl::{bytes_of, map_f32, Ovl, BLK};
use rayon::prelude::*;
use std::io::Write;

fn fold(s: &[f32], sh: u32) -> Vec<f32> { let mut d = vec![0f32; s.len()]; for i in 0..s.len() { d[i ^ (i >> sh)] = s[i]; } d }
fn same(a: &[f32], b: &[f32]) -> usize { a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count() }

fn info(o: &Ovl, bytes: usize) {
    let ne: usize = o.recs.iter().map(|r| r.slots.len()).sum();
    let nc = o.recs.iter().filter(|r| !r.cs.is_empty()).count();
    println!("overlay: {bytes} bytes, base {} ({} bytes, sum {:016x}), derived sum {:016x}", o.name, o.base_len, o.base_sum, o.full_sum);
    println!("  {} blocks of {} changed, {nc} with a constant, {ne} exceptions, {} weights written", o.recs.len(), o.base_len as usize / 4 / BLK, o.written());
    for r in o.recs.iter().filter(|r| !r.cs.is_empty()) { println!("  block {} (table {} pattern {}): constants {:?} and {} exceptions", r.blk, r.blk / 8, r.blk % 8, r.cs, r.slots.len()); }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t0 = std::time::Instant::now();
    match a.get(1).map(|s| s.as_str()) {
        Some("diff") => {
            let via = a.get(5).map(|p| Ovl::read(p).unwrap()); let o = Ovl::diff(&a[2], &a[3], via.as_ref()); let v = o.to_bytes();
            let tmp = format!("{}.tmp", a[4]); std::fs::write(&tmp, &v).unwrap(); std::fs::rename(&tmp, &a[4]).unwrap();
            info(&o, v.len()); println!("diff: {:.1} s", t0.elapsed().as_secs_f64());
        }
        Some("info") => { let o = Ovl::read(&a[2]).unwrap(); info(&o, std::fs::metadata(&a[2]).unwrap().len() as usize); }
        Some("check") => {
            let o = Ovl::read(&a[3]).unwrap(); let (b, d) = (map_f32(&a[2]), map_f32(&a[4]));
            assert_eq!(b.len(), d.len());
            let bs = g2048::net::w_checksum(bytes_of(b)); let ds = g2048::net::w_checksum(bytes_of(d));
            println!("base sum {:016x} (overlay says {:016x}), derived sum {:016x} (overlay says {:016x})", bs, o.base_sum, ds, o.full_sum);
            assert_eq!((bs, ds), (o.base_sum, o.full_sum), "checksums differ");
            let nb = b.len() / BLK;
            let bad: Vec<(usize, usize, usize)> = (0..nb).into_par_iter().map(|k| {
                let (bb, db) = (&b[k * BLK..(k + 1) * BLK], &d[k * BLK..(k + 1) * BLK]);
                let mut x = bb.to_vec(); if let Some(r) = o.rec(k) { r.apply(&mut x, 63); }
                let e63 = same(&x, db);
                // folded order: relabel the base, apply at i ^ (i >> 7), compare with the relabelled derived block
                let e7 = if o.rec(k).is_some() { let mut f = fold(bb, g2048::net::FOLD_SH); o.rec(k).unwrap().apply(&mut f, g2048::net::FOLD_SH); same(&f, &fold(db, g2048::net::FOLD_SH)) } else { 0 };
                (k, e63, e7) }).collect();
            let (n63, n7): (usize, usize) = bad.iter().fold((0, 0), |s, x| (s.0 + x.1, s.1 + x.2));
            for x in bad.iter().filter(|x| x.1 + x.2 > 0) { println!("  block {}: {} wrong in file order, {} wrong folded", x.0, x.1, x.2); }
            println!("check: {} blocks, {n63} weights wrong in file order, {n7} wrong folded: {} ({:.1} s)", nb, if n63 + n7 == 0 { "SAME" } else { "DIFFERENT" }, t0.elapsed().as_secs_f64());
            if n63 + n7 > 0 { std::process::exit(1); }
        }
        Some("make") => {
            let o = Ovl::read(&a[3]).unwrap(); let b = map_f32(&a[2]);
            assert_eq!(g2048::net::w_checksum(bytes_of(b)), o.base_sum, "the base is not the overlay's base");
            let tmp = format!("{}.tmp", a[4]); let mut f = std::io::BufWriter::with_capacity(1 << 22, std::fs::File::create(&tmp).unwrap());
            for k in 0..b.len() / BLK { let mut x = b[k * BLK..(k + 1) * BLK].to_vec(); if let Some(r) = o.rec(k) { r.apply(&mut x, 63); } f.write_all(bytes_of(&x)).unwrap(); }
            f.flush().unwrap(); drop(f); std::fs::rename(&tmp, &a[4]).unwrap();
            println!("make: {} ({:.1} s)", a[4], t0.elapsed().as_secs_f64());
        }
        _ => { eprintln!("usage: repr_netovl diff BASE FULL OUT | check BASE OVL FULL | make BASE OVL OUT | info OVL"); std::process::exit(2); }
    }
}
