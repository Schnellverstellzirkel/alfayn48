//! repr_resid2 DIR HSTEP BSTEP OUT: repr_resid plus RESID_SAMPLE=k (keep a state when a hash of (family, layer, index) falls in 1/k:
//! a uniform sample, unlike BSTEP, which always keeps block 0 of every layer). RESID_ALL=1: OUT holds every searched state
//! as 14 bytes (board u64, mask u8, legal u8, search move u8, out u8, family u16, layer u16) for a rule study. Base: repr_resid DIR HSTEP BSTEP OUT (data agent 2026-11-25): the residual of a blku mask table (uni6x) against the live CPU search, for a
//! residual store (Syzygy's don't-care rule): a stored state needs an entry only when the search's move falls outside its mask.
//! Reads every advised state (enumeration of repr_rule) of the layers h % HSTEP == 0 and the blocks of 4096 indices b % BSTEP == 0;
//! RESID_PART=i/K keeps the (family, layer) units with unit % K == i (chunks of the full run). Search: f94 (CLOS_NET, the player's
//! layout env), probability pruning 0.05, the live depth rule (6-ply at 0 or 1 empty cells, 5 at 2, else 4). A state whose mask holds
//! every legal move is don't-care (no search). OUT: 10-byte records (board on the family frame u64, mask u8, legal u8) of the
//! exceptions. RESID_NOSEARCH=1: no search (count and dump only). RESID_POOL=prefix: every enumerated advised state's board as a raw
//! u64 LE pool file (luck --pool), 2,000,000 boards a file: prefix_000.bin, prefix_001.bin, ... (architecture's G2048_BLIST=3 mode).
//! Prints states, don't-care, searched, exceptions, ms a search on one thread.
use g2048::{blku::UMask, zs, search::Search, board::Tables};
use rayon::prelude::*;
use std::arch::x86_64::_pdep_u64;
const ZCH: usize = 16384;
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
    let a: Vec<String> = std::env::args().collect(); let dir = &a[1]; let hstep: usize = a[2].parse().unwrap(); let bstep: usize = a[3].parse().unwrap();
    let (pi, pk): (usize, usize) = std::env::var("RESID_PART").map_or((0, 1), |v| { let p: Vec<usize> = v.split('/').map(|x| x.parse().unwrap()).collect(); (p[0], p[1]) });
    let um = UMask::open(dir); let t = &um.t; let tabs = Tables::new();
    let net = g2048::net::Net::load_from_sum(&std::env::var("CLOS_NET").expect("CLOS_NET"), "8x6", 30720).0;
    let samp: u64 = std::env::var("RESID_SAMPLE").map_or(1, |v| v.parse().unwrap()); let nosearch = std::env::var("RESID_NOSEARCH").is_ok(); let all = std::env::var("RESID_ALL").is_ok(); let pref = std::env::var("RESID_POOL").ok(); let pool = pref.is_some();
    const PCH: usize = 2_000_000; let mut pbuf: Vec<u64> = Vec::new(); let mut nfile = 0usize;
    let flush = |v: &[u64], nf: &mut usize| { let p = format!("{}_{:03}.bin", pref.as_ref().unwrap(), *nf); let bytes: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect(); std::fs::write(&p, &bytes).unwrap(); *nf += 1; };
    let mut out: Vec<u8> = Vec::new(); let (mut nst, mut dc, mut ns, mut ne, mut st) = (0u64, 0u64, 0u64, 0u64, 0f64); let mut unit = 0usize; let t0 = std::time::Instant::now();
    for (fi, fam) in t.fams.iter().enumerate() {
        let fd = format!("{dir}/F{fi}"); let nl = fam.nl;
        for h in 0..=fam.x.hmax { if h % hstep != 0 { continue; } let n = fam.x.len(h) * nl; if n == 0 { continue; } unit += 1; if unit % pk != pi { continue; }
            let Some((bits, nib, _)) = unpack(&fd, h) else { continue; };
            if std::env::var("RESID_DEBUG").is_ok() { eprintln!("unit {unit}: family {fi} layer {h}: {n} indices, {} entries", bits.iter().map(|x| x.count_ones() as usize).sum::<usize>()); }
            let nblk = (n + 4095) / 4096; let mut pre = vec![0usize; nblk + 1];
            for b in 0..nblk { let lo = b * 512; let hi = ((b + 1) * 512).min(bits.len()); pre[b + 1] = pre[b] + if lo < hi { bits[lo..hi].iter().map(|x| x.count_ones() as usize).sum::<usize>() } else { 0 }; }
            let res = (0..nblk).into_par_iter().filter(|b| b % bstep == 0).fold(|| (Vec::<u8>::new(), 0u64, 0u64, 0u64, 0u64, 0f64, Vec::<u64>::new()), |mut acc, b| { unsafe {
                let mut s = Search::new(&net, &tabs); s.cprob = 0.05; let mut k = pre[b]; let mut pl: Vec<u64> = Vec::new();
                for i in b * 4096..((b + 1) * 4096).min(n) { if i / 8 >= bits.len() || bits[i / 8] >> (i % 8) & 1 == 0 { continue; }
                    let m = (nib[k / 2] >> (4 * (k & 1))) & 15; k += 1; if m == 0 { continue; }
                    if samp > 1 && ((((fi as u64) << 48 ^ (h as u64) << 36 ^ i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) % samp != 0) { continue; }
                    let (q, l) = (i / nl, i % nl); let c = fam.x.unrank(h, q); let bd = _pdep_u64(c, fam.x.fm[l]) | fam.arr[l];
                    acc.1 += 1; if pool { pl.push(bd); } let mut legal = 0u8; for d in 0..4 { if fam.x.mv(bd, d).0 != bd { legal |= 1 << d; } }
                    if legal & !m == 0 { acc.2 += 1; continue; } if nosearch { continue; }
                    let e = (0..16).filter(|&z| (bd >> (4 * z)) & 15 == 0).count(); let p = if e <= 1 { 6 } else if e == 2 { 5 } else { 4 };
                    let t1 = std::time::Instant::now(); let Some((ba, _, _)) = s.choose(bd, p) else { continue; }; acc.5 += t1.elapsed().as_secs_f64(); acc.3 += 1;
                    let outm = !(0..4).any(|d2| m >> d2 & 1 == 1 && fam.x.mv(bd, d2).0 == ba); if outm { acc.4 += 1; }
                    if all { let sd = (0..4).find(|&d| tabs.mv(bd, d).0 == ba).unwrap_or(9) as u8; acc.0.extend_from_slice(&bd.to_le_bytes()); acc.0.extend_from_slice(&[m, legal, sd, outm as u8]); acc.0.extend_from_slice(&(fi as u16).to_le_bytes()); acc.0.extend_from_slice(&(h as u16).to_le_bytes()); }
                    else if outm { acc.0.extend_from_slice(&bd.to_le_bytes()); acc.0.push(m); acc.0.push(legal); } } acc.6.extend_from_slice(&pl); } acc })
                .reduce(|| (Vec::new(), 0, 0, 0, 0, 0.0, Vec::new()), |mut x, mut y| { x.0.append(&mut y.0); x.6.append(&mut y.6); (x.0, x.1 + y.1, x.2 + y.2, x.3 + y.3, x.4 + y.4, x.5 + y.5, x.6) });
            out.extend_from_slice(&res.0); pbuf.extend_from_slice(&res.6);
            while pbuf.len() >= PCH { let rest = pbuf.split_off(PCH); flush(&pbuf, &mut nfile); pbuf = rest; }
            nst += res.1; dc += res.2; ns += res.3; ne += res.4; st += res.5;
        }
        if fi % 8 == 7 { eprintln!("family {fi}: {nst} states, {ns} searched, {ne} exceptions, {:.0} s", t0.elapsed().as_secs_f64()); }
    }
    if !pbuf.is_empty() { flush(&pbuf, &mut nfile); }
    if pool { println!("pool: {nfile} files of up to {PCH} boards, {nst} boards"); }
    std::fs::write(&a[4], &out).unwrap();
    println!("{dir} part {pi}/{pk}, layers h % {hstep}, blocks % {bstep}: {nst} advised states, {dc} don't-care ({:.2}%), {ns} searched, {ne} exceptions ({:.3}% of the states, {:.3}% of the searched); {:.2} ms a search on one thread; {:.0} s",
        100.0 * dc as f64 / nst.max(1) as f64, 100.0 * ne as f64 / nst.max(1) as f64, 100.0 * ne as f64 / ns.max(1) as f64, 1e3 * st / ns.max(1) as f64, t0.elapsed().as_secs_f64());
}
