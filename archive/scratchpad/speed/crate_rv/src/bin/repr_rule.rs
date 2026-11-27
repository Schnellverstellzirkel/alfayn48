//! repr_rule DIR [HSTEP] (data agent 2026-11-24, round 4: rule plus exceptions on an exact mask table)
//! Reads every advised state of a blku mask table (DIR = blk/uni8q style: meta.txt, arr.bin, F{f}/L{h}.zb/.zn/.zi/.cnt).
//! A state is advised when its mask m (moves within eps of the best) is not every legal move; elsewhere any legal move
//! is exact. For each rule R that names one move, a state is an exception when R's move is not in m. Exact play =
//! play R, and look up the stored move only on the exceptions. Rules:
//!   order o (24 fixed priority orders of left, right, up, down on the family's frame: first legal move),
//!   per-arrangement order (the best order kept per family and arrangement: 5 bits each),
//!   per-arrangement-and-layer order (per family, layer and arrangement),
//!   greedy (most empty cells after the move, ties by the best global order).
//!   net (RULE_NET=weights, 8x6, tables from RULE_NETSUM, default 31744): the network's greedy move, reward plus the
//!   value of the afterstate (the move that is played with no search).
//! RULE_DUMP=file RULE_DUMPK=k: write every k-th advised state as 16 bytes (board on the family frame u64, mask, legal,
//!   family, 0, layer u16, empties after left/right/up/down as 4 nibbles u16), for the decision-tree fit.
//! RULE_BSTEP=k: only every k-th block of 4096 indices in a layer (a sample inside the layers).
//! HSTEP: read only layers h with h % HSTEP == 0 (a sample; default 1 = all). Prints counts and the size of an
//! Elias-Fano exception list (indices) plus 2 bits per exception, against the bytes of the table's files.
use g2048::{blku::UMask, zs};
use rayon::prelude::*;
use std::arch::x86_64::_pdep_u64;
const ZCH: usize = 16384;
fn perms() -> Vec<[usize; 4]> { let mut v = Vec::new(); for a in 0..4 { for b in 0..4 { for c in 0..4 { for d in 0..4 {
    let p = [a, b, c, d]; if (0..4).all(|x| p.contains(&x)) { v.push(p); } } } } } v }
fn unpack(dir: &str, h: usize) -> Option<(Vec<u8>, Vec<u8>, usize)> {
    let zi = std::fs::read(format!("{dir}/L{h}.zi")).ok()?; let zi: Vec<u64> = zi.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let nb = zi[0] as usize; let ob = &zi[2..3 + nb]; let on = &zi[3 + nb..];
    let rd = |e: &str, off: &[u64]| -> Vec<u8> { let f = std::fs::read(format!("{dir}/L{h}.{e}")).unwrap();
        let parts: Vec<Vec<u8>> = (0..off.len() - 1).into_par_iter().map(|c| { let mut raw = vec![0u8; ZCH]; let n = zs::decompress(&f[off[c] as usize..off[c + 1] as usize], &mut raw); raw.truncate(n); raw }).collect();
        parts.concat() };
    let bytes: usize = ["zb", "zn", "zi", "cnt"].iter().map(|e| std::fs::metadata(format!("{dir}/L{h}.{e}")).map_or(0, |m| m.len() as usize)).sum();
    Some((rd("zb", ob), rd("zn", on), bytes))
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let dir = &a[1]; let hstep: usize = a.get(2).map_or(1, |v| v.parse().unwrap());
    let um = UMask::open(dir); let t = &um.t; let ps = perms(); let np = ps.len();
    let bstep: usize = std::env::var("RULE_BSTEP").map_or(1, |v| v.parse().unwrap());
    let net: Option<g2048::net::Net> = std::env::var("RULE_NET").ok().map(|p| { let ms: u64 = std::env::var("RULE_NETSUM").map_or(31744, |v| v.parse().unwrap());
        let (n, tb) = g2048::net::Net::load_from_sum(&p, "8x6", ms); eprintln!("net {p}: tables {tb:?}"); n });
    let dumpk: usize = std::env::var("RULE_DUMPK").map_or(0, |v| v.parse().unwrap()); let mut dump: Vec<u8> = Vec::new();
    let tabs = g2048::board::Tables::new(); let mut net_exc = 0u64; let mut net_cnt = 0u64;
    let (mut tot_states, mut adv, mut bytes, mut single) = (0u64, 0u64, 0u64, 0u64);
    let mut glob = vec![0u64; np]; let mut greedy_exc = vec![0u64; np];
    let mut per_arr: Vec<Vec<u64>> = t.fams.iter().map(|f| vec![0u64; f.nl * np]).collect();
    let mut per_arr_layer_best = 0u64; let mut per_arr_layer_adv = 0u64;
    let t0 = std::time::Instant::now();
    for (fi, fam) in t.fams.iter().enumerate() {
        let fd = format!("{dir}/F{fi}"); let nl = fam.nl;
        for h in 0..=fam.x.hmax { if h % hstep != 0 { continue; } let n = fam.x.len(h) * nl; if n == 0 { continue; }
            let Some((bits, nib, by)) = unpack(&fd, h) else { continue; }; tot_states += (n / bstep) as u64; bytes += (by / bstep) as u64;
            // prefix counts of advised states per 4096 indices, to walk blocks in parallel
            let nblk = (n + 4095) / 4096; let mut pre = vec![0usize; nblk + 1];
            for b in 0..nblk { let lo = b * 512; let hi = ((b + 1) * 512).min(bits.len()); pre[b + 1] = pre[b] + if lo < hi { bits[lo..hi].iter().map(|x| x.count_ones() as usize).sum::<usize>() } else { 0 }; }
            // per block: counts per (arrangement, order), greedy per order, singles
            let res = (0..nblk).into_par_iter().filter(|b| b % bstep == 0).fold(|| (vec![0u64; nl * np], vec![0u64; np], 0u64, 0u64, 0u64, Vec::<u8>::new()), |mut acc, b| { unsafe {
                let mut k = pre[b];
                for i in b * 4096..((b + 1) * 4096).min(n) { if i / 8 >= bits.len() || bits[i / 8] >> (i % 8) & 1 == 0 { continue; }
                    let m = (nib[k / 2] >> (4 * (k & 1))) & 15; let kk = k; k += 1; if m == 0 { continue; }
                    let (q, l) = (i / nl, i % nl); let c = fam.x.unrank(h, q); let bd = _pdep_u64(c, fam.x.fm[l]) | fam.arr[l];
                    let mut legal = 0u8; let mut emp = [0u32; 4];
                    for d in 0..4 { let (b2, _) = fam.x.mv(bd, d); if b2 != bd { legal |= 1 << d; emp[d] = (0..16).filter(|&z| (b2 >> (4 * z)) & 15 == 0).count() as u32; } }
                    acc.3 += 1; if m.count_ones() == 1 { acc.2 += 1; }
                    if dumpk > 0 && kk % dumpk == 0 { acc.5.extend_from_slice(&bd.to_le_bytes()); acc.5.extend_from_slice(&[m, legal, fi as u8, 0]); acc.5.extend_from_slice(&(h as u16).to_le_bytes());
                        let e: u16 = (0..4).map(|d| (emp[d].min(15) as u16) << (4 * d)).sum(); acc.5.extend_from_slice(&e.to_le_bytes()); }
                    if let Some(nt) = &net { let (mut bv, mut ba) = (f32::MIN, 0u64);
                        for d in 0..4 { let (a2, r) = tabs.mv(bd, d); if a2 != bd { let v = r as f32 + nt.v(a2); if v > bv { bv = v; ba = a2; } } }
                        if !(0..4).any(|d2| m >> d2 & 1 == 1 && fam.x.mv(bd, d2).0 == ba) { acc.4 += 1; } }
                    let mx = (0..4).filter(|&d| legal >> d & 1 == 1).map(|d| emp[d]).max().unwrap_or(0);
                    for (o, p) in ps.iter().enumerate() {
                        let d = *p.iter().find(|&&d| legal >> d & 1 == 1).unwrap();
                        if m >> d & 1 == 0 { acc.0[l * np + o] += 1; }
                        let g = *p.iter().find(|&&d| legal >> d & 1 == 1 && emp[d] == mx).unwrap();
                        if m >> g & 1 == 0 { acc.1[o] += 1; }
                    } } } acc })
                .reduce(|| (vec![0u64; nl * np], vec![0u64; np], 0u64, 0u64, 0u64, Vec::<u8>::new()), |mut x, mut y| { x.5.append(&mut y.5); for (p, q) in x.0.iter_mut().zip(&y.0) { *p += q; } for (p, q) in x.1.iter_mut().zip(&y.1) { *p += q; } x.2 += y.2; x.3 += y.3; x.4 += y.4; x });
            if net.is_some() { net_exc += res.4; net_cnt += res.3; }
            dump.extend_from_slice(&res.5);
            adv += res.3; single += res.2; per_arr_layer_adv += res.3;
            for (o, v) in res.1.iter().enumerate() { greedy_exc[o] += v; }
            for l in 0..nl { let row = &res.0[l * np..(l + 1) * np]; per_arr_layer_best += *row.iter().min().unwrap();
                for o in 0..np { glob[o] += row[o]; per_arr[fi][l * np + o] += row[o]; } }
        }
        eprintln!("family {fi} done, {:.0} s, {} advised so far", t0.elapsed().as_secs_f64(), adv);
    }
    let ef = |k: u64, n: u64| -> f64 { if k == 0 { return 0.0; } let r = (n as f64 / k as f64).log2().max(0.0).ceil(); k as f64 * (2.0 + r + 2.0) / 8.0 };
    let (bo, be) = glob.iter().enumerate().min_by_key(|x| x.1).map(|(o, &v)| (o, v)).unwrap();
    let pa: u64 = per_arr.iter().map(|v| v.chunks(np).map(|r| *r.iter().min().unwrap()).sum::<u64>()).sum();
    let ge = greedy_exc[bo];
    let names = ["L", "R", "U", "D"]; let pn = |o: usize| ps[o].iter().map(|&d| names[d]).collect::<String>();
    println!("table {dir}, layers h % {hstep} == 0: {tot_states} states, {adv} advised ({:.2}%), {single} with one move ({:.2}% of advised), files {:.3} GB ({:.3} bits per state)",
        100.0 * adv as f64 / tot_states as f64, 100.0 * single as f64 / adv.max(1) as f64, bytes as f64 / 1e9, 8.0 * bytes as f64 / tot_states as f64);
    let line = |name: &str, k: u64| println!("  {:<44} {:>14} exceptions = {:.4}% of advised, {:>10.3} per million states, list {:.4} GB ({:.1}x smaller than the files)",
        name, k, 100.0 * k as f64 / adv.max(1) as f64, 1e6 * k as f64 / tot_states as f64, ef(k, tot_states) / 1e9, bytes as f64 / ef(k, tot_states).max(1.0));
    line(&format!("best fixed order {}", pn(bo)), be);
    let mut srt: Vec<(u64, usize)> = glob.iter().enumerate().map(|(o, &v)| (v, o)).collect(); srt.sort();
    println!("  orders, best five: {}", srt.iter().take(5).map(|(v, o)| format!("{} {:.3}%", pn(*o), 100.0 * *v as f64 / adv.max(1) as f64)).collect::<Vec<_>>().join(", "));
    line("best order per arrangement", pa);
    line("best order per arrangement and layer", per_arr_layer_best);
    line(&format!("greedy most empties, ties {}", pn(bo)), ge);
    if let Ok(f) = std::env::var("RULE_DUMP") { std::fs::write(&f, &dump).unwrap(); println!("dump {f}: {} states", dump.len() / 16); }
    if net.is_some() { line("network greedy (reward + afterstate value)", net_exc); let _ = net_cnt; }
    let _ = per_arr_layer_adv;
}
