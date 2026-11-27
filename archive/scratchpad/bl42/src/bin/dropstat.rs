//! dropstat (Lean agent, 2026-11-26): the lab's search-drop on a live masked table.
//!   dropstat MASKDIR WEIGHTS PLY EVERY [--hash K]
//! A masked table (blku/blkud --maskout) stores an allowed-move code for every state where some legal move is not
//! allowed (code 0 means every legal move is allowed). A stored state can be dropped when a PLY-ply search on the
//! network WEIGHTS ("8x6") already plays an allowed move there: the player then reads code 0 and plays the search's move.
//! For the family layers (f, h) with (1009 f + 7919 h) % EVERY == 0, every stored state is decoded and searched,
//! and the layer is recompressed as write_sparse_z does, with and without the states the search reproduces.
//! --hash K searches only the stored states whose index hash is 0 mod K (shares only, no bytes).
//! Prints per run: states, stored states, share reproduced, bytes of the files, bytes recompressed, bytes after the drop.
//! Two drops: code 0 (the bitmap of stored states changes) and code 15 (all four moves, never stored by the solver,
//! so free as a mark: the bitmap stays and the reproduced codes become one symbol). The codes are in table directions.
use g2048::{blkl::ZCH, blku::UMask, board::Tables, net::Net, search::Search};
use rayon::prelude::*;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

fn frames(dir: &str, h: usize, ext: &str, off: &[u64], total: usize) -> Vec<u8> {
    let data = std::fs::read(format!("{dir}/L{h}.{ext}")).unwrap(); let mut o = Vec::with_capacity(total + ZCH);
    for w in off.windows(2) { let mut raw = vec![0u8; ZCH]; let n = g2048::zs::decompress(&data[w[0] as usize..w[1] as usize], &mut raw); o.extend_from_slice(&raw[..n]); }
    o
}
/// the codes of every state of a layer, from the files of write_sparse_z
fn decode(dir: &str, h: usize, n: usize) -> Option<Vec<u8>> {
    let zi: Vec<u64> = std::fs::read(format!("{dir}/L{h}.zi")).ok()?.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let nb = zi[0] as usize; let (ob, on) = (&zi[2..3 + nb], &zi[3 + nb..]);
    let bits = frames(dir, h, "zb", ob, (n + 7) / 8); let nib = frames(dir, h, "zn", on, 0);
    let mut mk = vec![0u8; n]; let mut k = 0usize;
    for i in 0..n { if i / 8 < bits.len() && bits[i / 8] >> (i % 8) & 1 != 0 { mk[i] = (nib[k / 2] >> (4 * (k & 1))) & 15; k += 1; } }
    Some(mk)
}
/// bytes of a layer written by write_sparse_z: (zb, zn + zi + cnt)
fn zbytes(mk: &[u8]) -> (u64, u64) {
    let mut bits = vec![0u8; (mk.len() + 7) / 8]; for (i, &m) in mk.iter().enumerate() { if m != 0 { bits[i / 8] |= 1 << (i % 8); } }
    let nz: Vec<u8> = mk.iter().copied().filter(|&m| m != 0).collect();
    let nib: Vec<u8> = (0..(nz.len() + 1) / 2).map(|i| nz[2 * i] | if 2 * i + 1 < nz.len() { nz[2 * i + 1] << 4 } else { 0 }).collect();
    let z = |d: &[u8]| -> (u64, u64) { let fr: Vec<usize> = d.par_chunks(ZCH).map(|c| g2048::zs::compress(c, 3).len()).collect(); (fr.iter().sum::<usize>() as u64, fr.len() as u64) };
    let ((b1, n1), (b2, n2)) = (z(&bits), z(&nib)); (b1, b2 + 8 * (2 + n1 + 1 + n2 + 1) + 8 * (mk.len() as u64 / 4096 + 1))
}
fn fsize(dir: &str, h: usize) -> u64 { ["zb", "zn", "zi", "cnt"].iter().map(|e| std::fs::metadata(format!("{dir}/L{h}.{e}")).map_or(0, |m| m.len())).sum() }

/// dropstat trace MASKDIR WEIGHTS PLY[,PLY...] -- TRACE.tr ...: on every traced live board where the table advises,
/// whether a PLY-ply search plays an allowed move, and whether it plays the move the live player played.
fn trace(a: &[String]) {
    let u = UMask::open(&a[2]); let tb = Tables::new(); let net = Net::load(&a[3], "8x6");
    let plies: Vec<u32> = a[4].split(',').map(|x| x.parse().unwrap()).collect(); let k = a.iter().position(|x| x == "--").unwrap();
    let mut pts: Vec<(u64, u64, [bool; 4])> = Vec::new(); let mut ngames = 0usize;
    for tr in &a[k + 1..] {
        use std::io::Read; let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(tr).unwrap()); let mut buf = vec![0u8; 1 << 23]; let mut cur: Vec<u64> = Vec::new();
        loop { let mut got = 0; while got < buf.len() { let q = f.read(&mut buf[got..]).unwrap(); if q == 0 { break; } got += q; } if got == 0 { break; }
            for c in buf[..got].chunks_exact(8) { let x = u64::from_le_bytes(c.try_into().unwrap());
                if x != 0 { cur.push(x); continue; } ngames += 1;
                for w in cur.chunks_exact(2) { if let Some(ok) = u.advise(w[0], |d| tb.mv(w[0], d).0) { pts.push((w[0], w[1], ok)); } }
                cur.clear(); } }
    }
    let mut distinct: Vec<u64> = pts.iter().map(|p| p.0).collect(); distinct.sort_unstable(); distinct.dedup();
    let free = pts.iter().filter(|p| p.2.iter().filter(|&&x| x).count() > 1).count();
    println!("{}: {ngames} games, {} advised visits ({:.2} a game) on {} boards; {} visits allow more than one move", a[2], pts.len(), pts.len() as f64 / ngames.max(1) as f64, distinct.len(), free);
    for &ply in &plies {
        let t0 = std::time::Instant::now();
        let r: Vec<(bool, bool)> = pts.par_chunks(1024).flat_map_iter(|ch| { let s = Search::new(&net, &tb);
            ch.iter().map(|&(b, a2, ok)| match s.choose(b, ply) { Some((x, _, d)) => (ok[d], x == a2), None => (false, false) }).collect::<Vec<_>>().into_iter() }).collect();
        let (ag, same) = (r.iter().filter(|x| x.0).count(), r.iter().filter(|x| x.1).count());
        println!("  {ply}-ply: plays an allowed move on {:.2}% of the advised visits, the live player's move on {:.2}% ({:.0} s)", 100.0 * ag as f64 / r.len().max(1) as f64, 100.0 * same as f64 / r.len().max(1) as f64, t0.elapsed().as_secs_f64());
    }
}
/// dropstat merge LIVE NEW OUT [--advised]: a mask with NEW's code where NEW is narrower than LIVE or disjoint from it, and LIVE's
/// code everywhere else (code 0 = every legal move). The two tables must have the same list and layers.
fn merge(a: &[String]) {
    let (live, new, out) = (&a[2], &a[3], &a[4]); let u = UMask::open(new); let t = &u.t;
    // --advised: take NEW's code only where LIVE advises (LIVE code 0 stays 0), so the mask keeps LIVE's size
    let advised = a.iter().any(|x| x == "--advised");
    let (ml, mn) = (std::fs::read_to_string(format!("{live}/meta.txt")).unwrap(), std::fs::read_to_string(format!("{new}/meta.txt")).unwrap());
    let key = |m: &str| -> Vec<String> { m.split_whitespace().enumerate().filter(|(i, _)| *i != 4).map(|(_, x)| x.to_string()).collect() };
    assert!(key(&ml) == key(&mn), "the two tables differ: {ml} / {mn}");
    assert!(std::fs::read(format!("{live}/arr.bin")).unwrap() == std::fs::read(format!("{new}/arr.bin")).unwrap(), "arr.bin differs");
    std::fs::create_dir_all(out).unwrap(); for f in ["meta.txt", "arr.bin", "reg.bin"] { let _ = std::fs::copy(format!("{new}/{f}"), format!("{out}/{f}")); }
    let mut k = [0u64; 6]; // same, narrower (taken), disjoint (taken), wider, overlapping, live-only stored
    for f in 0..t.fams.len() { let fam = &t.fams[f];
        for h in 0..=t.hcaps[fam.reg].min(fam.x.hmax) { let n = fam.x.len(h) * fam.nl; if n == 0 { continue; }
            let (Some(l), Some(w)) = (decode(&format!("{live}/F{f}"), h, n), decode(&format!("{new}/F{f}"), h, n)) else { continue; };
            let m: Vec<u8> = l.iter().zip(&w).map(|(&x, &y)| {
                let c = if x == y { 0 } else if y != 0 && (x == 0 || y & !x == 0) { 1 } else if x != 0 && y != 0 && x & y == 0 { 2 } else if x != 0 && (y == 0 || x & !y == 0) { 3 } else { 4 };
                k[c] += 1; if (c == 1 || c == 2) && !(advised && x == 0) { y } else { x } }).collect();
            std::fs::create_dir_all(format!("{out}/F{f}")).unwrap(); g2048::blkl::write_sparse_z(&format!("{out}/F{f}"), h, &m); } }
    println!("merge {live} + {new} -> {out}: same {}, narrower taken {}, disjoint taken {}, wider kept live {}, overlapping kept live {}", k[0], k[1], k[2], k[3], k[4]);
}
/// dropstat mcheck LIVE NEW OUT [--advised]: decode the three masks and check OUT state by state against the merge rule
fn mcheck(a: &[String]) {
    let (live, new, out) = (&a[2], &a[3], &a[4]); let advised = a.iter().any(|x| x == "--advised"); let u = UMask::open(new); let t = &u.t;
    let (mut n_all, mut taken, mut bad) = (0u64, 0u64, 0u64);
    for f in 0..t.fams.len() { let fam = &t.fams[f];
        for h in 0..=t.hcaps[fam.reg].min(fam.x.hmax) { let n = fam.x.len(h) * fam.nl; if n == 0 { continue; }
            let (l, w, o) = (decode(&format!("{live}/F{f}"), h, n), decode(&format!("{new}/F{f}"), h, n), decode(&format!("{out}/F{f}"), h, n));
            let (Some(l), Some(w)) = (l, w) else { assert!(o.is_none(), "F{f} L{h}: OUT has a layer the inputs lack"); continue; };
            let o = o.unwrap_or_else(|| panic!("F{f} L{h}: OUT layer missing"));
            for i in 0..n { let (x, y) = (l[i], w[i]); n_all += 1;
                let take = x != y && ((y != 0 && (x == 0 || y & !x == 0)) || (x != 0 && y != 0 && x & y == 0)) && !(advised && x == 0);
                let want = if take { taken += 1; y } else { x }; if o[i] != want { bad += 1; } } } }
    println!("mcheck {out}: {n_all} states, {taken} take the new code, {bad} differ from the merge rule");
}
/// probe [--home HEX] [--homed HEX] MASKDIR... -- HEX...: per board its tile sum, the kind of each legal move against the
/// first table (W the target made at home, w made away, C the cascade shortcut at home, c away, X an exit, I inside),
/// then each table's allowed set (all: in the table and every legal move allowed; -: not in the table).
fn probe(a: &[String]) {
    use g2048::blku::{doubled_t, fits, pattern8, tile_sum};
    let t = Tables::new(); let pre: Vec<&String> = a[2..].iter().take_while(|x| *x != "--").collect();
    let hx = |k: &str, d: u64| pre.iter().position(|x| *x == k).map_or(d, |i| u64::from_str_radix(pre[i + 1], 16).unwrap());
    let (hw, hd) = (pattern8(hx("--home", 0xbcde)), pattern8(hx("--homed", 0xacde)));
    let dirs: Vec<&String> = pre.iter().enumerate().filter(|(i, x)| !x.starts_with("--") && (*i == 0 || !pre[i - 1].starts_with("--"))).map(|(_, x)| *x).collect();
    let bs: Vec<&String> = a.iter().skip_while(|x| *x != "--").skip(1).collect();
    let ums: Vec<UMask> = dirs.iter().map(|d| UMask::open(d)).collect(); let nm = ['L', 'R', 'U', 'D']; let u0 = &ums[0].t;
    let has = |b: u64, v: u64| (0..16).any(|i| (b >> (4 * i)) & 15 == v);
    for h in bs { let b = u64::from_str_radix(h, 16).unwrap(); let s = tile_sum(b); let r = u0.reg_of(s); let mut line = format!("{h} sum {s} kinds");
        for d in 0..4 { let y = t.mv(b, d).0; if y == b { continue; }
            let k = if has(y, u0.target) { if fits(y, &hw) { 'W' } else { 'w' } } else if u0.dup > 0 && doubled_t(y, u0.dup, u0.target) { if fits(y, &hd) { 'C' } else { 'c' } }
                else if u0.find(y, r).is_none() { 'X' } else { 'I' };
            line += &format!(" {}{}", nm[d], k); }
        for (i, u) in ums.iter().enumerate() { let inl = u.t.find(b, u.t.reg_of(s)).map_or(false, |(f, _, _)| u.t.layer(f, s).is_some());
            let al: String = match u.advise(b, |d| t.mv(b, d).0) { None => if inl { "all".into() } else { "-".into() }, Some(m) => (0..4).filter(|&d| m[d]).map(|d| nm[d]).collect() };
            line += &format!(" | {}: {}", dirs[i].trim_end_matches('/').rsplit('/').next().unwrap(), al); }
        println!("{line}"); }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map_or(false, |x| x == "mcheck") { return mcheck(&a); }
    if a.get(1).map_or(false, |x| x == "trace") { return trace(&a); }
    if a.get(1).map_or(false, |x| x == "merge") { return merge(&a); }
    if a.get(1).map_or(false, |x| x == "probe") { return probe(&a); }
    if a.len() < 5 { eprintln!("dropstat MASKDIR WEIGHTS PLY EVERY [--hash K]"); std::process::exit(2); }
    let dir = &a[1]; let ply: u32 = a[3].parse().unwrap(); let every: usize = a[4].parse().unwrap();
    let hk: u64 = a.iter().position(|x| x == "--hash").map_or(1, |i| a[i + 1].parse().unwrap());
    let u = UMask::open(dir); let tb = Tables::new(); let net = Net::load(&a[2], "8x6"); let t = &u.t;
    let (mut states, mut stored, mut searched, mut agree, mut files) = (0u64, 0u64, 0u64, 0u64, 0u64); let (mut rez, mut drop, mut mark) = ((0u64, 0u64), (0u64, 0u64), (0u64, 0u64));
    let add = |x: &mut (u64, u64), y: (u64, u64)| { x.0 += y.0; x.1 += y.1; };
    let (low, nolegal) = (AtomicU64::new(0), AtomicU64::new(0)); let t0 = std::time::Instant::now(); let mut layers = 0;
    let mut by_code = [[0u64; 2]; 16];
    for f in 0..t.fams.len() {
        let fam = &t.fams[f]; let fd = format!("{dir}/F{f}"); let nl = fam.nl;
        for h in 0..=t.hcaps[fam.reg].min(fam.x.hmax) {
            if (1009 * f + 7919 * h) % every != 0 { continue; }
            let n = fam.x.len(h) * nl; if n == 0 { continue; }
            let Some(mk) = decode(&fd, h, n) else { continue; }; layers += 1; states += n as u64;
            // per stored state: 0 = not searched, 1 = searched and reproduced, 2 = searched and not reproduced
            let res: Vec<u8> = mk.par_chunks(4096).enumerate().flat_map_iter(|(bi, ch)| {
                let s = Search::new(&net, &tb); let mut o = vec![0u8; ch.len()];
                for (q, &m) in ch.iter().enumerate() { if m == 0 { continue; } let i = bi * 4096 + q;
                    if hk > 1 && ((i as u64 ^ ((f as u64) << 40) ^ ((h as u64) << 52)).wrapping_mul(0x9E3779B97F4A7C15) >> 40) % hk != 0 { continue; }
                    let (rank, j) = (i / nl, i % nl);
                    let b = unsafe { std::arch::x86_64::_pdep_u64(fam.x.unrank(h, rank), fam.x.fm[j]) | fam.arr[j] };
                    if g2048::board::max_exp(b) < 14 { low.fetch_add(1, Relaxed); }
                    let mut ok = [false; 4];
                    for d2 in 0..4 { if m >> d2 & 1 == 0 { continue; } let ta = unsafe { fam.x.mv(b, d2).0 };
                        for e in 0..4 { let (x, _) = tb.mv(b, e); if x != b && x == ta { ok[e] = true; } } }
                    o[q] = match s.choose(b, ply) { Some((_, _, d)) => if ok[d] { 1 } else { 2 }, None => { nolegal.fetch_add(1, Relaxed); 2 } };
                }
                o.into_iter() }).collect();
            let st = mk.iter().filter(|&&m| m != 0).count() as u64; stored += st;
            for (i, &m) in mk.iter().enumerate() { if res[i] != 0 { by_code[m as usize][(res[i] - 1) as usize] += 1; } }
            let se = res.iter().filter(|&&r| r != 0).count() as u64; let ag = res.iter().filter(|&&r| r == 1).count() as u64; searched += se; agree += ag;
            if hk == 1 { files += fsize(&fd, h); add(&mut rez, zbytes(&mk));
                let md: Vec<u8> = mk.iter().zip(&res).map(|(&m, &r)| if r == 1 { 0 } else { m }).collect(); add(&mut drop, zbytes(&md));
                let m15: Vec<u8> = mk.iter().zip(&res).map(|(&m, &r)| if r == 1 { 15 } else { m }).collect(); add(&mut mark, zbytes(&m15)); }
        }
        eprintln!("family {f} done: {layers} layers, {states} states, {stored} stored, {searched} searched, reproduced {:.4}, {:.0} s", agree as f64 / searched.max(1) as f64, t0.elapsed().as_secs_f64());
    }
    println!("{dir}, {ply}-ply search, layers with (1009 f + 7919 h) % {every} == 0: {layers} layers, {states} states, {stored} stored ({:.2}%)", 100.0 * stored as f64 / states.max(1) as f64);
    println!("searched {searched}; the search plays an allowed move on {agree} ({:.2}%); boards without a 16384 {}; no legal move {}", 100.0 * agree as f64 / searched.max(1) as f64, low.load(Relaxed), nolegal.load(Relaxed));
    for c in 1..16 { let [y, nn] = by_code[c]; if y + nn > 0 { println!("  code {c:2} ({}): searched {}, reproduced {:.2}%", (0..4).filter(|d| c >> d & 1 != 0).map(|d| ['L', 'R', 'U', 'D'][d]).collect::<String>(), y + nn, 100.0 * y as f64 / (y + nn) as f64); } }
    if hk == 1 { let tot = |x: (u64, u64)| x.0 + x.1;
        println!("bytes: files {files}; recompressed {} (bitmap {}, codes {})", tot(rez), rez.0, rez.1);
        println!("  dropped to code 0: {} (bitmap {}, codes {}), {:.2} times smaller", tot(drop), drop.0, drop.1, tot(rez) as f64 / tot(drop).max(1) as f64);
        println!("  marked code 15 (bitmap kept): {} (bitmap {}, codes {}), {:.2} times smaller", tot(mark), mark.0, mark.1, tot(rez) as f64 / tot(mark).max(1) as f64); }
    println!("{:.0} s", t0.elapsed().as_secs_f64());
}
