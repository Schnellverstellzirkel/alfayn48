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
/// exitpipe NEXTMASK BANDS_IN BANDS_OUT: the valuer of blkud --exitval pipe:CMD with exits split by destination. Per layer it
/// reads u64 s, u64 n and n canonical exit afterstates, and answers n f32: the band value of s (lines "LO HI V") from BANDS_IN
/// when the exit lies in the family of the table NEXTMASK at tile sum s (its arrangement is listed and the layer exists), else
/// from BANDS_OUT, times blku::surv1 of the exit; 0 outside every band, as --exitval sums1 with --outv 0. With the same file
/// twice it gives the bytes of --exitval sums1. Prints per layer and in all, on stderr, how many exits were in the family.
fn exitpipe(a: &[String]) {
    use std::io::{Read, Write}; use g2048::blku::surv1;
    let u = UMask::open(&a[2]);
    let rd = |p: &str| -> Vec<(u64, u64, f32)> { std::fs::read_to_string(p).unwrap().lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).map(|l| { let q: Vec<&str> = l.split_whitespace().collect(); (q[0].parse().unwrap(), q[1].parse().unwrap(), q[2].parse().unwrap()) }).collect() };
    let (bi, bo) = (rd(&a[3]), rd(&a[4])); let band = |v: &[(u64, u64, f32)], s: u64| v.iter().find(|q| q.0 <= s && s <= q.1).map_or(0f32, |q| q.2);
    let mut i = std::io::BufReader::with_capacity(1 << 22, std::io::stdin().lock()); let mut o = std::io::BufWriter::with_capacity(1 << 22, std::io::stdout().lock());
    let (mut nin, mut nall, mut nl) = (0u64, 0u64, 0u64);
    loop { let mut h = [0u8; 16]; if i.read_exact(&mut h).is_err() { break; }
        let s = u64::from_le_bytes(h[..8].try_into().unwrap()); let n = u64::from_le_bytes(h[8..].try_into().unwrap()) as usize;
        let mut raw = vec![0u8; n * 8]; i.read_exact(&mut raw).unwrap(); let r = u.t.reg_of(s); let (vi, vo) = (band(&bi, s), band(&bo, s));
        let fl: Vec<bool> = raw.par_chunks_exact(8).map(|c| { let b = u64::from_le_bytes(c.try_into().unwrap()); u.t.find(b, r).map_or(false, |(f, _, _)| u.t.layer(f, s).is_some()) }).collect();
        let k = fl.iter().filter(|&&x| x).count() as u64; nin += k; nall += n as u64; nl += 1;
        let v: Vec<f32> = raw.chunks_exact(8).zip(&fl).map(|(c, &x)| (if x { vi } else { vo }) * surv1(u64::from_le_bytes(c.try_into().unwrap()))).collect();
        o.write_all(unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 4) }).unwrap(); o.flush().unwrap();
        if std::env::var("BLKUD_EXITLOG").is_ok() { eprintln!("exitpipe: tile sum {s}: {n} exits, {k} in the next table (band in {vi}, out {vo})"); } }
    eprintln!("exitpipe: {nall} exits over {nl} layers, {nin} ({:.2}%) in the family of {}", 100.0 * nin as f64 / nall.max(1) as f64, a[2]);
}
/// splice LIVE NEW OUT SMIN: a mask that is LIVE below the tile sum SMIN and NEW from SMIN on (the same list: meta and arr equal).
/// OUT/F{f}/L{h}.* are symbolic links to the layer files of LIVE (cs + 2h < SMIN) or NEW (cs + 2h >= SMIN); meta.txt, arr.bin and reg.bin
/// are copied from LIVE. A layer NEW does not store stays without files (no advice there), as in NEW.
fn splice(a: &[String]) {
    let (live, new, out, smin): (&str, &str, &str, u64) = (&a[2], &a[3], &a[4], a[5].parse().unwrap());
    for fl in ["meta.txt", "arr.bin"] { assert_eq!(std::fs::read(format!("{live}/{fl}")).unwrap(), std::fs::read(format!("{new}/{fl}")).unwrap(), "{fl} differs"); }
    std::fs::create_dir_all(out).unwrap(); for fl in ["meta.txt", "arr.bin", "reg.bin"] { if let Ok(d) = std::fs::read(format!("{live}/{fl}")) { std::fs::write(format!("{out}/{fl}"), d).unwrap(); } }
    let u = UMask::open(live); let (mut nl, mut nn) = (0u64, 0u64);
    for (f, fam) in u.t.fams.iter().enumerate() { let od = format!("{out}/F{f}"); std::fs::create_dir_all(&od).unwrap();
        for (src, pick_new) in [(live, false), (new, true)] { let Ok(rd) = std::fs::read_dir(format!("{src}/F{f}")) else { continue };
            for e in rd { let e = e.unwrap(); let name = e.file_name().into_string().unwrap(); let Some(h) = name.strip_prefix('L').and_then(|x| x.split('.').next()).and_then(|x| x.parse::<u64>().ok()) else { continue };
                if (fam.cs + 2 * h >= smin) != pick_new { continue; }
                std::os::unix::fs::symlink(std::fs::canonicalize(e.path()).unwrap(), format!("{od}/{name}")).unwrap(); if pick_new { nn += 1 } else { nl += 1 } } } }
    println!("splice {out}: {nl} layer files from {live} (tile sums under {smin}), {nn} from {new}");
}
/// exitset MASK SMIN SMAX: the exits the mask's allowed moves take, per 64-wide tile-sum band in [SMIN, SMAX]: states, allowed moves,
/// allowed exit moves (to an afterstate off the list that is neither the target nor the doubled rule), and states with an allowed exit.
/// Allowed = the stored code, or every legal move where the code is 0. Each state counts once (no visit weights).
fn exitset(a: &[String]) {
    use g2048::blku::doubled_t;
    let u = UMask::open(&a[2]); let t = &u.t; let (smin, smax): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let has = |b: u64, v: u64| (0..16).any(|i| (b >> (4 * i)) & 15 == v);
    let mut band: std::collections::BTreeMap<u64, [u64; 4]> = std::collections::BTreeMap::new();
    for (f, fam) in t.fams.iter().enumerate() { let fd = format!("{}/F{f}", a[2]); let nl = fam.nl;
        for h in 0..=t.hcaps[fam.reg].min(fam.x.hmax) { let s = fam.cs + 2 * h as u64; if s < smin || s > smax || t.layer(f, s).is_none() { continue; }
            let n = fam.x.len(h) * nl; if n == 0 { continue; } let r = t.reg_of(s);
            let mk = decode(&fd, h, n).unwrap_or_else(|| vec![0u8; n]);
            let c: [u64; 4] = mk.par_chunks(4096).enumerate().map(|(bi, ch)| { let mut c = [0u64; 4];
                for (q, &m) in ch.iter().enumerate() { let i = bi * 4096 + q; let (rank, j) = (i / nl, i % nl);
                    let b = unsafe { std::arch::x86_64::_pdep_u64(fam.x.unrank(h, rank), fam.x.fm[j]) | fam.arr[j] }; c[0] += 1; let mut any = false;
                    for d in 0..4 { let y = unsafe { fam.x.mv(b, d).0 }; if y == b || (m != 0 && m >> d & 1 == 0) { continue; } c[1] += 1;
                        if has(y, t.target) || (t.dup > 0 && doubled_t(y, t.dup, t.target)) { continue; }
                        if t.find(y, r).is_none() { c[2] += 1; any = true; } }
                    if any { c[3] += 1; } }
                c }).reduce(|| [0u64; 4], |x, y| [x[0] + y[0], x[1] + y[1], x[2] + y[2], x[3] + y[3]]);
            let e = band.entry((s - smin) / 64 * 64 + smin).or_insert([0; 4]); for k in 0..4 { e[k] += c[k]; } } }
    let tot: u64 = band.values().map(|v| v[2]).sum();
    for (lo, v) in &band { println!("{lo}-{}: {} states, {} allowed moves, {} allowed exits ({:.4} a state, {:.2}% of all exits), {} states with an allowed exit", lo + 63, v[0], v[1], v[2], v[2] as f64 / v[0].max(1) as f64, 100.0 * v[2] as f64 / tot.max(1) as f64, v[3]); }
    println!("exitset {}: {tot} allowed exits at tile sums {smin} to {smax}", a[2]);
}
/// trace2 UMASKDIR OUT.rec LO HI -- TRACE.tr...: archcal trace without the network (V written as 0, the same 24-byte records): for
/// every traced board b (--tracex traces, TRACE.out next to each) with LO <= tile sum < HI where the table advises, every legal move:
/// u64 afterstate, u32 game, f32 0, u8 class (0 inside, 1 list exit, 2 cap exit, 3 target or doubled), u8 played, u8 won, u8 d, u32 tile sum.
fn trace2(a: &[String]) {
    use g2048::blku::{doubled_t, tile_sum}; use std::io::Write;
    let u = UMask::open(&a[2]); let t = Tables::new(); let (lo, hi): (u64, u64) = (a[4].parse().unwrap(), a[5].parse().unwrap());
    let has = |b: u64, v: u64| (0..16).any(|i| (b >> (4 * i)) & 15 == v);
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[3]).unwrap()); let (mut g0, mut nrec) = (0u32, 0u64);
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        assert!(won.len() >= gs.len(), "{tr}: {} games, {} out lines", gs.len(), won.len());
        let recs: Vec<Vec<u8>> = gs.par_iter().enumerate().map(|(gi, g)| { let mut r = Vec::new();
            for k in 0..g.len() / 2 { let (b, x) = (g[2 * k], g[2 * k + 1]); let s = tile_sum(b); if s < lo || s >= hi { continue; }
                if u.advise(b, |d| t.mv(b, d).0).is_none() { continue; } let reg = u.t.reg_of(s);
                for d in 0..4 { let y = t.mv(b, d).0; if y == b { continue; }
                    let c: u8 = if has(y, u.t.target) || (u.t.dup > 0 && doubled_t(y, u.t.dup, u.t.target)) { 3 } else { match u.t.find(y, reg) { None => 1, Some((f2, _, _)) => if u.t.layer(f2, s).is_none() { 2 } else { 0 } } };
                    r.extend(y.to_le_bytes()); r.extend((g0 + gi as u32).to_le_bytes()); r.extend(0f32.to_le_bytes()); r.extend([c, (y == x) as u8, won[gi] as u8, d as u8]); r.extend((s as u32).to_le_bytes()); } }
            r }).collect();
        for r in &recs { nrec += r.len() as u64 / 24; o.write_all(r).unwrap(); } g0 += gs.len() as u32; }
    eprintln!("trace2: {g0} games, {nrec} records");
}
/// sqexit UMASKDIR LO OUT.txt -- TRACE.tr... (Lean 2026-11-27, coordinator's sq8y line): where real play leaves a mask table. Per game:
/// the entry is the first board of tile sum >= LO with advice; the exit is the first later board without advice. One line per game
/// with an entry: game, won, kind (0 in the domain but no advice, 1 arrangement not listed, 2 listed without a layer, 3 the board holds
/// the target or is doubled, 4 the game ends with advice on every board), entry sum, exit sum, advised boards, exit board, the
/// afterstate played into it (hex).
fn sqexit(a: &[String]) {
    use g2048::blku::{doubled_t, tile_sum}; use std::io::Write;
    let u = UMask::open(&a[2]); let t = Tables::new(); let lo: u64 = a[3].parse().unwrap();
    let has = |b: u64, v: u64| (0..16).any(|i| (b >> (4 * i)) & 15 == v);
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[4]).unwrap()); let mut g0 = 0u32;
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        let lines: Vec<String> = gs.par_iter().enumerate().filter_map(|(gi, g)| { let n = g.len() / 2;
            let adv = |k: usize| { let b = g[2 * k]; u.advise(b, |d| t.mv(b, d).0).is_some() };
            let e = (0..n).find(|&k| tile_sum(g[2 * k]) >= lo && adv(k))?; let mut k = e + 1; while k < n && adv(k) { k += 1; }
            let (kind, b, y) = if k >= n { (4u8, g[2 * (n - 1)], g[2 * (n - 1) + 1]) } else { let b = g[2 * k]; let s = tile_sum(b);
                let kd = if has(b, u.t.target) || (u.t.dup > 0 && doubled_t(b, u.t.dup, u.t.target)) { 3 } else { match u.t.find(b, u.t.reg_of(s)) { None => 1, Some((f, _, _)) => if u.t.layer(f, s).is_none() { 2 } else { 0 } } };
                (kd, b, g[2 * k - 1]) };
            Some(format!("{} {} {} {} {} {} {:016x} {:016x}\n", g0 + gi as u32, won[gi] as u8, kind, tile_sum(g[2 * e]), tile_sum(b), k - e, b, y)) }).collect();
        for l in &lines { o.write_all(l.as_bytes()).unwrap(); } g0 += gs.len() as u32; }
    eprintln!("sqexit: {g0} games");
}
/// sqexit2 UMASKDIR LO OUT.txt -- TRACE.tr... (Lean 2026-11-27): where real play leaves a mask table's DOMAIN (not its advice). Per game:
/// the entry is the first board of tile sum >= LO inside the domain; the exit is the first later board outside it. One line per game:
/// game, won, kind (1 the played afterstate's arrangement is not listed, 2 listed without a layer, 5 the afterstate is inside and the
/// spawned board has no layer, 3 the board holds the target or is doubled, 4 the game ends inside), entry sum, exit sum, boards inside,
/// boards inside with advice, exit board, the afterstate played into it (hex).
fn sqexit2(a: &[String]) {
    use g2048::blku::{doubled_t, tile_sum}; use std::io::Write;
    let u = UMask::open(&a[2]); let t = Tables::new(); let lo: u64 = a[3].parse().unwrap();
    let has = |b: u64, v: u64| (0..16).any(|i| (b >> (4 * i)) & 15 == v);
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[4]).unwrap()); let mut g0 = 0u32;
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        let lines: Vec<String> = gs.par_iter().enumerate().filter_map(|(gi, g)| { let n = g.len() / 2;
            let term = |b: u64| has(b, u.t.target) || (u.t.dup > 0 && doubled_t(b, u.t.dup, u.t.target));
            let inside = |k: usize| { let b = g[2 * k]; !term(b) && u.t.locate(b).is_some() };
            let e = (0..n).find(|&k| tile_sum(g[2 * k]) >= lo && inside(k))?; let mut k = e + 1; let mut na = 0;
            { let b = g[2 * e]; if u.advise(b, |d| t.mv(b, d).0).is_some() { na += 1; } }
            while k < n && inside(k) { let b = g[2 * k]; if u.advise(b, |d| t.mv(b, d).0).is_some() { na += 1; } k += 1; }
            let (kind, b, y) = if k >= n { (4u8, g[2 * (n - 1)], g[2 * (n - 1) + 1]) } else { let b = g[2 * k]; let y = g[2 * k - 1]; let sy = tile_sum(y);
                let kd = if term(b) || term(y) { 3 } else { match u.t.find(y, u.t.reg_of(sy)) { None => 1, Some((f, _, _)) => if u.t.layer(f, sy).is_none() { 2 } else { 5 } } };
                (kd, b, y) };
            Some(format!("{} {} {} {} {} {} {} {:016x} {:016x}\n", g0 + gi as u32, won[gi] as u8, kind, tile_sum(g[2 * e]), tile_sum(b), k - e, na, b, y)) }).collect();
        for l in &lines { o.write_all(l.as_bytes()).unwrap(); } g0 += gs.len() as u32; }
    eprintln!("sqexit2: {g0} games");
}
/// rowbreak LO HI OUT.txt UMASK1 UMASK2 -- TRACE.tr... (Lean 2026-11-27, coordinator's top-row study): every played move of tile sum
/// LO..HI that breaks the top row. A board is turned (8 symmetries) so the 16384 is in cell 0 and the 8192 in cell 1; the row is whole
/// when cells 2 and 3 hold the 4096 and the 2048. One line per break: game, won, tile sum, move index, legal moves (bits), the moves
/// whose afterstate keeps the row whole (bits), the played move, the advice of UMASK1 and UMASK2 (bits, 16 = none), 1 if the row is
/// whole again on a later board under HI, the board (hex).
fn rowbreak(a: &[String]) {
    use g2048::blku::tile_sum; use g2048::blkt::fsym; use std::io::Write;
    let (lo, hi): (u64, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap()); let t = Tables::new();
    let u1 = UMask::open(&a[5]); let u2 = UMask::open(&a[6]);
    let whole = |b: u64| (0..8).any(|k| { let c = fsym(b, k); c & 15 == 14 && (c >> 4) & 15 == 13 && (c >> 8) & 15 == 12 && (c >> 12) & 15 == 11 });
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[4]).unwrap()); let mut g0 = 0u32;
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        let lines: Vec<String> = gs.par_iter().enumerate().flat_map_iter(|(gi, g)| { let n = g.len() / 2; let mut out = Vec::new();
            for k in 0..n { let (b, x) = (g[2 * k], g[2 * k + 1]); let s = tile_sum(b); if s < lo || s >= hi || !whole(b) || whole(x) { continue; }
                let (mut legal, mut keep, mut pd) = (0u8, 0u8, 9u8);
                for d in 0..4 { let y = t.mv(b, d).0; if y == b { continue; } legal |= 1 << d; if whole(y) { keep |= 1 << d; } if y == x { pd = d as u8; } }
                let adv = |u: &UMask| u.advise(b, |d| t.mv(b, d).0).map_or(16u8, |m| (0..4).fold(0u8, |acc, d| acc | ((m[d] as u8) << d)));
                let again = ((k + 1)..n).any(|j| tile_sum(g[2 * j]) < hi && whole(g[2 * j]));
                // the class of each move's afterstate in UMASK1: 0 inside with a layer, 1 arrangement not listed, 2 listed without a layer, 3 illegal
                let cl = (0..4).fold(0u8, |acc, d| { let y = t.mv(b, d).0; let c = if y == b { 3 } else { match u1.t.find(y, u1.t.reg_of(s)) { None => 1, Some((f, _, _)) => if u1.t.layer(f, s).is_none() { 2 } else { 0 } } }; acc | (c << (2 * d)) });
                out.push(format!("{} {} {} {} {} {} {} {} {} {} {:016x} {}\n", g0 + gi as u32, won[gi] as u8, s, k, legal, keep, pd, adv(&u1), adv(&u2), again as u8, b, cl)); }
            out.into_iter() }).collect();
        for l in &lines { o.write_all(l.as_bytes()).unwrap(); } g0 += gs.len() as u32; }
    eprintln!("rowbreak: {g0} games");
}
/// rowdec LO HI OUT.txt UMASK -- TRACE.tr... (Lean 2026-11-27): every board of tile sum LO..HI with the top row whole (as in rowbreak)
/// where one legal move keeps the row and another breaks it. One line: game, won, tile sum, legal (bits), keepers (bits), played move,
/// UMASK advice (bits, 16 = none), 1 if the played move keeps the row.
fn rowdec(a: &[String]) {
    use g2048::blku::tile_sum; use g2048::blkt::fsym; use std::io::Write;
    let (lo, hi): (u64, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap()); let t = Tables::new(); let u1 = UMask::open(&a[5]);
    let whole = |b: u64| (0..8).any(|k| { let c = fsym(b, k); c & 15 == 14 && (c >> 4) & 15 == 13 && (c >> 8) & 15 == 12 && (c >> 12) & 15 == 11 });
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[4]).unwrap()); let mut g0 = 0u32;
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        let lines: Vec<String> = gs.par_iter().enumerate().flat_map_iter(|(gi, g)| { let n = g.len() / 2; let mut out = Vec::new();
            for k in 0..n { let (b, x) = (g[2 * k], g[2 * k + 1]); let s = tile_sum(b); if s < lo || s >= hi || !whole(b) { continue; }
                let (mut legal, mut keep, mut pd) = (0u8, 0u8, 9u8);
                for d in 0..4 { let y = t.mv(b, d).0; if y == b { continue; } legal |= 1 << d; if whole(y) { keep |= 1 << d; } if y == x { pd = d as u8; } }
                if keep == 0 || keep == legal { continue; }
                let adv = u1.advise(b, |d| t.mv(b, d).0).map_or(16u8, |m| (0..4).fold(0u8, |acc, d| acc | ((m[d] as u8) << d)));
                out.push(format!("{} {} {} {} {} {} {} {}\n", g0 + gi as u32, won[gi] as u8, s, legal, keep, pd, adv, whole(x) as u8)); }
            out.into_iter() }).collect();
        for l in &lines { o.write_all(l.as_bytes()).unwrap(); } g0 += gs.len() as u32; }
    eprintln!("rowdec: {g0} games");
}
/// handoff OUT.txt STORE UM0..UM5 -- TRACE.tr... (Lean 2026-11-27, coordinator's handoff study): for each game and each handoff
/// (0: st11k to uni6x at 30720, 1: uni6x to uni8q at 31744, 2: uni8q to sq8y at 32640, 3: the mask store STORE in uni8q's place at
/// 31744), the arrival board (the first board at the handoff's tile sum) and the stage after it (up to the next handoff's sum).
/// UM0..UM5 are the live UMASK tables in their order (sq8y uni8q st11k uni6x st13c st12i). In the list: the next table locates the
/// board (handoff 3: the store holds its canonical board). One line per game and handoff: game won h arrival_sum in_list home
/// in_later boards_outside src0..src6 (the first table in live order that advises on each board outside before the game enters the
/// list; 6 = no table: frames, envelope or search) adv_u8 held_adv adv_not_held held_noadv (handoff 3 only: over the stage, boards
/// where uni8q advises, of those held by the store, not held, and held boards where uni8q gives no advice). home: the largest tile in
/// a corner. Revised: game won h arrival_sum in_list home exit_sum exit_home boards_outside src0..src6 passed last_sum adv held_adv
/// adv_not_held held_noadv. exit_sum: the tile sum of the first board of the stage outside the list (0: none); passed: the game left
/// the stage by its sum or by the table's target; last_sum: the last board of the stage. Handoff 3's list: the store holds the
/// board or uni8q gives no advice there (outside = uni8q's advice is lost). Last three fields, for an exit after an in-list board
/// (handoffs 0 to 2): the layer that played the move before the exit (as src), its legal moves, and how many of them stay in the list
/// (afterstate with a 2 in its first empty cell); 9 = no such exit.
fn handoff(a: &[String]) {
    use g2048::blku::tile_sum; use std::io::{Read, Write};
    let out = &a[2]; let ms = g2048::chainstore::ChainStore::load(&a[3]).unwrap(); let um: Vec<UMask> = (4..10).map(|i| UMask::open(&a[i])).collect(); let t = Tables::new();
    let held = |b: u64| { let mut k = b; for s in 1..8 { let x = g2048::blkt::fsym(b, s); if x < k { k = x; } } ms.sc[0].get(k).is_some() };
    let src = |b: u64| -> usize { for i in 0..6 { if um[i].advise(b, |d| t.mv(b, d).0).is_some() { return i; } } 6 };
    let home = |b: u64| { let m = (0..16).map(|i| (b >> (4 * i)) & 15).max().unwrap(); [0usize, 3, 12, 15].iter().any(|&c| (b >> (4 * c)) & 15 == m) };
    let hs: [(u64, u64, usize); 4] = [(30720, 31744, 3), (31744, 32640, 1), (32640, u64::MAX, 0), (31744, 32640, 9)];
    let mut o = std::io::BufWriter::new(std::fs::File::create(out).unwrap()); let mut g0 = 0u32;
    let doit = |gs: &[Vec<u64>], won: &[bool], g0: u32| -> Vec<String> { gs.par_iter().enumerate().flat_map_iter(|(gi, g)| { let n = g.len() / 2; let mut lines = Vec::new();
        for (h, &(s0, s1, nx)) in hs.iter().enumerate() {
            let nt = if nx == 9 { &um[1].t } else { &um[nx].t };
            let term = |b: u64| (0..16).any(|c| (b >> (4 * c)) & 15 == nt.target) || (nt.dup > 0 && g2048::blku::doubled_t(b, nt.dup, nt.target));
            let inl = |b: u64| if nx == 9 { held(b) || um[1].advise(b, |d| t.mv(b, d).0).is_none() } else { nt.locate(b).is_some() };
            let Some(e) = (0..n).find(|&k| tile_sum(g[2 * k]) >= s0) else { continue }; let b0 = g[2 * e]; if tile_sum(b0) >= s1 || term(b0) { continue; }
            let il = inl(b0); let (mut xs, mut xh) = (0u64, 0u8); let mut nout = 0; let mut sc = [0u32; 7]; let (mut adv, mut ha, mut an, mut hn) = (0u32, 0u32, 0u32, 0u32);
            let (mut passed, mut last) = (false, tile_sum(b0)); let mut xc = [9u8; 3];
            for k in e..n { let b = g[2 * k]; let sb = tile_sum(b); if sb >= s1 || term(b) { passed = true; break; } last = sb;
                if !inl(b) { nout += 1; sc[src(b)] += 1; if xs == 0 { xs = sb; xh = home(b) as u8;
                    if k > e && nx != 9 { let pb = g[2 * (k - 1)]; xc[0] = src(pb) as u8; xc[1] = 0; xc[2] = 0;
                        for d in 0..4 { let y = t.mv(pb, d).0; if y == pb { continue; } xc[1] += 1; let z = (0..16).find(|&c| (y >> (4 * c)) & 15 == 0).map_or(y, |c| y | 1 << (4 * c)); if inl(z) { xc[2] += 1; } } } } }
                if nx == 9 { let ad = um[1].advise(b, |d| t.mv(b, d).0).is_some(); let hd = held(b); if ad { adv += 1; if hd { ha += 1; } else { an += 1; } } else if hd { hn += 1; } } }
            lines.push(format!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n", g0 + gi as u32, won[gi] as u8, h, tile_sum(b0), il as u8, home(b0) as u8, xs, xh, nout,
                sc.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" "), passed as u8, last, adv, ha, an, hn, xc[0], xc[1], xc[2])); }
        lines.into_iter() }).collect() };
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(tr).unwrap()); let mut buf = vec![0u8; 1 << 23];
        let (mut cur, mut gs, mut gw): (Vec<u64>, Vec<Vec<u64>>, Vec<bool>) = (Vec::new(), Vec::new(), Vec::new()); let mut gn = 0usize; let mut first = g0;
        loop { let mut got = 0; while got < buf.len() { let q = f.read(&mut buf[got..]).unwrap(); if q == 0 { break; } got += q; } if got == 0 { break; }
            for c in buf[..got].chunks_exact(8) { let x = u64::from_le_bytes(c.try_into().unwrap()); if x != 0 { cur.push(x); continue; }
                gs.push(std::mem::take(&mut cur)); gw.push(won[gn]); gn += 1;
                if gs.len() == 1024 { for l in doit(&gs, &gw, first) { o.write_all(l.as_bytes()).unwrap(); } first += gs.len() as u32; gs.clear(); gw.clear(); } } }
        if !gs.is_empty() { for l in doit(&gs, &gw, first) { o.write_all(l.as_bytes()).unwrap(); } }
        assert!(gn == won.len(), "{tr}: {gn} games in the trace, {} in the out file", won.len()); g0 += gn as u32; eprintln!("handoff: {tr} {gn} games"); }
    eprintln!("handoff: {g0} games");
}
/// hoprobe OUT.txt UM0..UM5 -- TRACE.tr... (Lean 2026-11-27, the coordinator's three exit probes): the exits of handoff.txt in the
/// uni6x stage (h 0, 30720 to 31744) and the uni8q stage (h 1, 31744 to 32640), with the boards. One line per exit after an in-list board:
/// game won h exit_sum exit_home pb y legal keep src adv_next adv_st11k nextkeep nextcorner back srcj advj playedj keepj deadp deadalt cornp cornalt
/// pb: the board before the exit, y: the afterstate played there (hex). legal, keep: bits of the legal moves and of those whose
/// afterstate (a 2 in its first empty cell) stays in the list. src: the first table in live order that advises on pb (6 none).
/// adv_next, adv_st11k: the advice bits of the stage's table and of st11k on pb (16 none). nextkeep, nextcorner: 1 if every move the
/// stage's table allows on pb stays in the list / keeps the largest tile in a corner (9 if it gives no advice).
/// For forced exits (keep 0): j is the latest board of the stage before pb with two or more list-keeping moves; back = pb's index
/// minus j's; srcj, advj: who advised at j and the stage table's bits; playedj, keepj: the move played and the keeping bits; deadp,
/// deadalt: the chance over the spawn that the board after the played move (the best other keeping move) has no list-keeping move;
/// cornp, cornalt: 1 if that afterstate keeps the largest tile in a corner. 99 / 9 when there is no such j.
fn hoprobe(a: &[String]) {
    use g2048::blku::tile_sum; use std::io::Write;
    let um: Vec<UMask> = (3..9).map(|i| UMask::open(&a[i])).collect(); let t = Tables::new();
    let src = |b: u64| -> usize { for i in 0..6 { if um[i].advise(b, |d| t.mv(b, d).0).is_some() { return i; } } 6 };
    let home = |b: u64| { let m = (0..16).map(|i| (b >> (4 * i)) & 15).max().unwrap(); [0usize, 3, 12, 15].iter().any(|&c| (b >> (4 * c)) & 15 == m) };
    let bits = |m: Option<[bool; 4]>| -> u32 { m.map_or(16, |m| (0..4).fold(0, |x, d| x | ((m[d] as u32) << d))) };
    let hs: [(u64, u64, usize); 2] = [(30720, 31744, 3), (31744, 32640, 1)];
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[2]).unwrap()); let mut g0 = 0u32;
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); drop(raw);
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        let lines: Vec<String> = gs.par_iter().enumerate().flat_map_iter(|(gi, g)| { let n = g.len() / 2; let mut out = Vec::new();
            for (h, &(s0, s1, nx)) in hs.iter().enumerate() { let nt = &um[nx].t;
                let term = |b: u64| (0..16).any(|c| (b >> (4 * c)) & 15 == nt.target) || (nt.dup > 0 && g2048::blku::doubled_t(b, nt.dup, nt.target));
                let inl = |b: u64| nt.locate(b).is_some();
                let sp2 = |y: u64| (0..16).find(|&c| (y >> (4 * c)) & 15 == 0).map_or(y, |c| y | 1 << (4 * c));
                let keepb = |b: u64| -> u32 { (0..4).fold(0, |x, d| { let y = t.mv(b, d).0; if y != b && inl(sp2(y)) { x | 1 << d } else { x } }) };
                let legalb = |b: u64| -> u32 { (0..4).fold(0, |x, d| if t.mv(b, d).0 != b { x | 1 << d } else { x }) };
                let dead = |y: u64| -> f64 { let e: Vec<usize> = (0..16).filter(|&c| (y >> (4 * c)) & 15 == 0).collect(); if e.is_empty() { return 1.0; } let mut p = 0.0;
                    for &c in &e { for (v, q) in [(1u64, 0.9), (2u64, 0.1)] { let b2 = y | v << (4 * c); if keepb(b2) == 0 { p += q / e.len() as f64; } } } p };
                let Some(e) = (0..n).find(|&k| tile_sum(g[2 * k]) >= s0) else { continue }; let b0 = g[2 * e]; if tile_sum(b0) >= s1 || term(b0) || !inl(b0) { continue; }
                let mut kx = None; for k in e..n { let b = g[2 * k]; if tile_sum(b) >= s1 || term(b) { break; } if !inl(b) { kx = Some(k); break; } }
                let Some(k) = kx else { continue }; if k == e { continue; }
                let (pb, y, xb) = (g[2 * (k - 1)], g[2 * (k - 1) + 1], g[2 * k]); let (lg, kp) = (legalb(pb), keepb(pb));
                let an = um[nx].advise(pb, |d| t.mv(pb, d).0); let a11 = um[2].advise(pb, |d| t.mv(pb, d).0);
                let (nk, nc) = match an { None => (9u8, 9u8), Some(m) => { let al: Vec<usize> = (0..4).filter(|&d| m[d]).collect();
                    ((al.iter().all(|&d| inl(sp2(t.mv(pb, d).0)))) as u8, (al.iter().all(|&d| home(t.mv(pb, d).0))) as u8) } };
                let mut tail = String::from("99 9 16 9 0 99 99 9 9 0 9 0 0");
                if kp == 0 { if let Some(j) = (e..k - 1).rev().find(|&j| keepb(g[2 * j]).count_ones() >= 2) { let bj = g[2 * j]; let yj = g[2 * j + 1];
                    let pd = (0..4).find(|&d| t.mv(bj, d).0 == yj).unwrap_or(9); let kj = keepb(bj); let dp = dead(yj);
                    let (mut da, mut ca, mut dd) = (2.0f64, 0u8, 9usize); for d in 0..4 { if kj >> d & 1 == 1 && d != pd { let ya = t.mv(bj, d).0; let x = dead(ya); if x < da { da = x; ca = home(ya) as u8; dd = d; } } }
                    tail = format!("{} {} {} {} {} {:.4} {:.4} {} {} {:016x} {} {:016x} {:016x}", k - 1 - j, src(bj), bits(um[nx].advise(bj, |d| t.mv(bj, d).0)), pd, kj, dp, da, home(yj) as u8, ca, bj, dd, yj, if dd < 4 { t.mv(bj, dd).0 } else { 0 }); } }
                out.push(format!("{} {} {} {} {} {:016x} {:016x} {} {} {} {} {} {} {} {}\n", g0 + gi as u32, won[gi] as u8, h, tile_sum(xb), home(xb) as u8, pb, y, lg, kp, src(pb), bits(an), bits(a11), nk, nc, tail)); }
            out.into_iter() }).collect();
        for l in &lines { o.write_all(l.as_bytes()).unwrap(); } g0 += gs.len() as u32; eprintln!("hoprobe: {tr}"); }
    eprintln!("hoprobe: {g0} games");
}
/// afters IN OUT (Lean 2026-11-27): for each hex board of IN (one a line), the board and its four afterstates (t.mv, hex).
fn afters(a: &[String]) { let t = Tables::new(); let mut o = String::new();
    for l in std::fs::read_to_string(&a[2]).unwrap().lines() { let b = u64::from_str_radix(l.trim(), 16).unwrap(); o += &format!("{:016x}", b); for d in 0..4 { o += &format!(" {:016x}", t.mv(b, d).0); } o += "\n"; }
    std::fs::write(&a[3], o).unwrap(); }
/// maskat UMASK IN (Lean 2026-11-27): for each hex board of IN, the stored mask of the table there: family, layer, whether the layer
/// file opens, the stored code (0 = every legal move ties within eps), or "none" when the table does not locate the board.
fn maskat(a: &[String]) { let u = UMask::open(&a[2]);
    for l in std::fs::read_to_string(&a[3]).unwrap().lines() { let b = u64::from_str_radix(l.trim(), 16).unwrap();
        match u.t.locate(b) { None => println!("{:016x} none", b), Some((_, f, h, j, c, _)) => { let fam = &u.t.fams[f];
            match g2048::blkl::ZLayer::open(&format!("{}/F{f}", a[2]), h) { None => println!("{:016x} F{f} L{h} no layer file", b),
                Some(z) => println!("{:016x} F{f} L{h} code {}", b, z.read(fam.x.rank(h, c) * fam.nl + j)) } } } } }
/// cleave OUT.txt UM0..UM5 -- TRACE.tr... (Lean 2026-11-27, where the 16384 comes off its corner): per game with a 16384, the first
/// played move that takes the 16384 from a corner to a cell that is not a corner. One line per game: game won n_leaves sum src legal
/// keep returns board after alt (hex) where n_leaves counts every such move in the game, sum is the tile sum at the first one, src the
/// first live table that advises there (6 none), legal and keep the bits of the legal moves and of those that keep the 16384 in a
/// corner, returns 1 if the 16384 is in a corner again later in the game, board and after the board and the played afterstate, alt the
/// afterstates of the corner-keeping moves joined by commas (0 if none). Games without a leave: sum 0. Then: the largest tile (exponent)
/// made by a merge in the leaving move itself, the largest made in the next 2, 4 and 8 moves, and the moves until the 16384 is in a
/// corner again (0 never).
fn cleave(a: &[String]) {
    use g2048::blku::tile_sum; use std::io::Write;
    let um: Vec<UMask> = (3..9).map(|i| UMask::open(&a[i])).collect(); let t = Tables::new();
    let src = |b: u64| -> usize { for i in 0..6 { if um[i].advise(b, |d| t.mv(b, d).0).is_some() { return i; } } 6 };
    let cell14 = |b: u64| (0..16).find(|&c| (b >> (4 * c)) & 15 == 14);
    let corner = |b: u64| cell14(b).map_or(false, |c| [0usize, 3, 12, 15].contains(&c));
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[2]).unwrap()); let mut g0 = 0u32;
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); drop(raw);
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        let lines: Vec<String> = gs.par_iter().enumerate().filter_map(|(gi, g)| { let n = g.len() / 2;
            if !(0..n).any(|k| cell14(g[2 * k]).is_some()) { return None; }
            let lv: Vec<usize> = (0..n).filter(|&k| corner(g[2 * k]) && cell14(g[2 * k + 1]).is_some() && !corner(g[2 * k + 1])).collect();
            let Some(&k) = lv.first() else { return Some(format!("{} {} 0 0 9 0 0 0 0 0 0 0 0 0 0 0\n", g0 + gi as u32, won[gi] as u8)) };
            let (b, y) = (g[2 * k], g[2 * k + 1]); let (mut lg, mut kp) = (0u32, 0u32); let mut alt: Vec<String> = Vec::new();
            for d in 0..4 { let z = t.mv(b, d).0; if z == b { continue; } lg |= 1 << d; if corner(z) { kp |= 1 << d; alt.push(format!("{:016x}", z)); } }
            let ret = (k + 1..n).any(|j| corner(g[2 * j]));
            let mexp = |b: u64, y: u64| -> u8 { let mut c = [0i32; 16]; for i in 0..16 { c[((b >> (4 * i)) & 15) as usize] += 1; c[((y >> (4 * i)) & 15) as usize] -= 1; }
                for e in (1..16).rev() { if c[e] != 0 { return if c[e] < 0 { e as u8 } else { 0 }; } } 0 };
            let mw = |w: usize| -> u8 { (k + 1..(k + 1 + w).min(n)).map(|j| mexp(g[2 * j], g[2 * j + 1])).max().unwrap_or(0) };
            let back = (k + 1..n).find(|&j| corner(g[2 * j])).map_or(0, |j| j - k);
            Some(format!("{} {} {} {} {} {} {} {} {:016x} {:016x} {} {} {} {} {} {}\n", g0 + gi as u32, won[gi] as u8, lv.len(), tile_sum(b), src(b), lg, kp, ret as u8, b, y, if alt.is_empty() { "0".to_string() } else { alt.join(",") },
                mexp(b, y), mw(2), mw(4), mw(8), back)) }).collect();
        for l in &lines { o.write_all(l.as_bytes()).unwrap(); } g0 += gs.len() as u32; eprintln!("cleave: {tr}"); }
    eprintln!("cleave: {g0} games");
}
/// cleaves LO OUT.txt UM0..UM5 -- TRACE.tr... (Lean 2026-11-27): every played move at tile sum LO and up that takes the 16384 from a
/// corner to a non-corner cell. One line per leave: game won sum src legal keep mexp0 mw2 mw4 mw8 back_moves back_sum board after alts
/// (as cleave; back_sum is the tile sum of the first later board with the 16384 in a corner, 0 never).
fn cleaves(a: &[String]) {
    use g2048::blku::tile_sum; use std::io::Write;
    let lo: u64 = a[2].parse().unwrap(); let um: Vec<UMask> = (4..10).map(|i| UMask::open(&a[i])).collect(); let t = Tables::new();
    let src = |b: u64| -> usize { for i in 0..6 { if um[i].advise(b, |d| t.mv(b, d).0).is_some() { return i; } } 6 };
    let cell14 = |b: u64| (0..16).find(|&c| (b >> (4 * c)) & 15 == 14);
    let corner = |b: u64| cell14(b).map_or(false, |c| [0usize, 3, 12, 15].contains(&c));
    let mexp = |b: u64, y: u64| -> u8 { let mut c = [0i32; 16]; for i in 0..16 { c[((b >> (4 * i)) & 15) as usize] += 1; c[((y >> (4 * i)) & 15) as usize] -= 1; }
        for e in (1..16).rev() { if c[e] != 0 { return if c[e] < 0 { e as u8 } else { 0 }; } } 0 };
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[3]).unwrap()); let mut g0 = 0u32;
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); drop(raw);
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        let lines: Vec<String> = gs.par_iter().enumerate().flat_map_iter(|(gi, g)| { let n = g.len() / 2; let mut out = Vec::new();
            for k in 0..n { let (b, y) = (g[2 * k], g[2 * k + 1]); if tile_sum(b) < lo || !corner(b) || cell14(y).is_none() || corner(y) { continue; }
                let (mut lg, mut kp) = (0u32, 0u32); let mut alt: Vec<String> = Vec::new();
                for d in 0..4 { let z = t.mv(b, d).0; if z == b { continue; } lg |= 1 << d; if corner(z) { kp |= 1 << d; alt.push(format!("{:016x}", z)); } }
                let mw = |w: usize| -> u8 { (k + 1..(k + 1 + w).min(n)).map(|j| mexp(g[2 * j], g[2 * j + 1])).max().unwrap_or(0) };
                let bk = (k + 1..n).find(|&j| corner(g[2 * j]));
                out.push(format!("{} {} {} {} {} {} {} {} {} {} {} {} {:016x} {:016x} {}\n", g0 + gi as u32, won[gi] as u8, tile_sum(b), src(b), lg, kp, mexp(b, y), mw(2), mw(4), mw(8),
                    bk.map_or(0, |j| j - k), bk.map_or(0, |j| tile_sum(g[2 * j])), b, y, if alt.is_empty() { "0".to_string() } else { alt.join(",") })); }
            out.into_iter() }).collect();
        for l in &lines { o.write_all(l.as_bytes()).unwrap(); } g0 += gs.len() as u32; eprintln!("cleaves: {tr}"); }
    eprintln!("cleaves: {g0} games");
}
/// winfeat LO HI STEP OUT -- TRACE.tr... (Lean 2026-11-27, upstream separation of the rank 1-2 games): per game, at each tile sum
/// S = LO, LO+STEP, .. HI, features of the first board at sum S or more; and every merge making 512 or more between LO and HI.
/// Lines "b game won S empty c16 chain chainx p8 p4 row breaks bigoff small smallsum" and "m game won sum exp empty_before".
/// c16: the 16384 in a corner. chain: links from the largest tile through adjacent cells to each next-largest tile (strictly smaller),
/// chainx: the links where the exponent drops by exactly 1. p8: the 8192 next to the 16384 on the 16384's edge (0), next to it off the
/// edge or with the 16384 off its corner (1), not next to it (2), no 8192 (3). p4: the 4096 next to the 8192 on the 16384-8192 line (0),
/// next to it off that line (1), not next to it (2), no 4096 or no line (3). row: 16384 8192 4096 2048 fill an edge in order from a
/// corner. breaks: rows and columns with more than two tiles that are not monotone. bigoff: tiles of 256 or more outside the chain.
/// small: tiles under 64; smallsum: their sum.
fn winfeat(a: &[String]) {
    use g2048::blku::tile_sum; use std::io::Write;
    let (lo, hi, st): (u64, u64, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap(), a[4].parse().unwrap());
    let nib = |b: u64, i: usize| ((b >> (4 * i)) & 15) as u8;
    let adj = |x: usize, y: usize| (x / 4 == y / 4 && (x as i32 - y as i32).abs() == 1) || (x % 4 == y % 4 && (x as i32 - y as i32).abs() == 4);
    let corner = |x: usize| x == 0 || x == 3 || x == 12 || x == 15;
    let edge_line = |x: usize, y: usize| (x / 4 == y / 4 && (x / 4 == 0 || x / 4 == 3)) || (x % 4 == y % 4 && (x % 4 == 0 || x % 4 == 3));
    let feat = |b: u64| -> String {
        let mut t: Vec<(u8, usize)> = (0..16).map(|i| (nib(b, i), i)).filter(|x| x.0 > 0).collect(); t.sort_by(|x, y| y.0.cmp(&x.0));
        let empty = 16 - t.len(); let c16 = corner(t[0].1) as u8;
        let mut chain = 0; let mut chainx = 0; for i in 0..t.len() - 1 { if t[i + 1].0 >= t[i].0 || !adj(t[i].1, t[i + 1].1) { break; } chain += 1; if t[i + 1].0 + 1 == t[i].0 { chainx += 1; } }
        let f = |e: u8| (0..16).find(|&i| nib(b, i) == e);
        let (c14, c13, c12, c11) = (f(14), f(13), f(12), f(11));
        let p8 = match (c14, c13) { (Some(x), Some(y)) => if adj(x, y) { if corner(x) && edge_line(x, y) { 0 } else { 1 } } else { 2 }, _ => 3 };
        let p4 = match (c14, c13, c12) { (Some(x), Some(y), Some(z)) if adj(x, y) => if adj(y, z) && z != x { if (x / 4 == y / 4 && y / 4 == z / 4) || (x % 4 == y % 4 && y % 4 == z % 4) { 0 } else { 1 } } else { 2 }, _ => 3 };
        let row = match (c14, c13, c12, c11) { (Some(x), Some(y), Some(z), Some(w)) => (corner(x) && corner(w) && adj(x, y) && adj(y, z) && adj(z, w) && edge_line(x, w) && edge_line(x, y)) as u8, _ => 0 };
        let mut breaks = 0; for k in 0..4 { for line in [[4 * k, 4 * k + 1, 4 * k + 2, 4 * k + 3], [k, k + 4, k + 8, k + 12]] {
            let v: Vec<i32> = line.iter().map(|&i| nib(b, i) as i32).filter(|&x| x > 0).collect(); if v.len() > 2 && v.windows(2).any(|w| w[1] > w[0]) && v.windows(2).any(|w| w[1] < w[0]) { breaks += 1; } } }
        let bigoff = t.iter().skip(chain + 1).filter(|x| x.0 >= 8).count(); let small: Vec<u64> = t.iter().filter(|x| x.0 < 6).map(|x| 1u64 << x.0).collect();
        format!("{empty} {c16} {chain} {chainx} {p8} {p4} {row} {breaks} {bigoff} {} {}", small.len(), small.iter().sum::<u64>()) };
    let mexp = |b: u64, y: u64| -> u8 { let mut c = [0i32; 16]; for i in 0..16 { c[nib(b, i) as usize] += 1; c[nib(y, i) as usize] -= 1; }
        for e in (1..16).rev() { if c[e] != 0 { return if c[e] < 0 { e as u8 } else { 0 }; } } 0 };
    let mine: u8 = std::env::var("WF_MINE").ok().and_then(|x| x.parse().ok()).unwrap_or(9); let mut o = std::io::BufWriter::new(std::fs::File::create(&a[5]).unwrap()); let mut g0 = 0u32;
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); drop(raw);
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        let lines: Vec<String> = gs.par_iter().enumerate().map(|(gi, g)| { let n = g.len() / 2; let gid = g0 + gi as u32; let wn = won[gi] as u8; let mut out = String::new();
            let mut k = 0; let mut s = lo; while s <= hi { while k < n && tile_sum(g[2 * k]) < s { k += 1; } if k >= n { break; } out += &format!("b {gid} {wn} {s} {} {k}\n", feat(g[2 * k])); s += st; }
            for k in 0..n { let (b, y) = (g[2 * k], g[2 * k + 1]); let sb = tile_sum(b); if sb < lo || sb >= hi { continue; } let e = mexp(b, y); if e >= mine { out += &format!("m {gid} {wn} {sb} {e} {} {k}\n", (0..16).filter(|&i| nib(b, i) == 0).count()); } }
            out }).collect();
        for l in &lines { o.write_all(l.as_bytes()).unwrap(); } g0 += gs.len() as u32; eprintln!("winfeat: {tr}"); }
    eprintln!("winfeat: {g0} games");
}
/// decs LIST LO HI OUT UM0..UM5 -- TRACE.tr... (Lean 2026-11-27): every move of the listed games (LIST: one game id per line, ids
/// counted over the traces in the order given) with board tile sum in [LO, HI). Line "game won k sum src legal board after", where src
/// is the first of the six tables that advises the board (6 = none, the search) and legal the bit set of legal moves.
fn decs(a: &[String]) {
    use g2048::blku::tile_sum; use std::io::Write;
    let want: std::collections::HashSet<u32> = std::fs::read_to_string(&a[2]).unwrap().lines().filter_map(|l| l.trim().parse().ok()).collect();
    let (lo, hi): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let um: Vec<UMask> = (6..12).map(|i| UMask::open(&a[i])).collect(); let t = Tables::new();
    let src = |b: u64| -> usize { for i in 0..6 { if um[i].advise(b, |d| t.mv(b, d).0).is_some() { return i; } } 6 };
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[5]).unwrap()); let mut g0 = 0u32;
    for tr in a.iter().skip_while(|x| *x != "--").skip(1) {
        let raw = std::fs::read(tr).unwrap(); let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); drop(raw);
        let won: Vec<bool> = std::fs::read_to_string(tr.replace(".tr", ".out")).unwrap().lines().map(|l| l.starts_with('1')).collect();
        let mut gs: Vec<&[u64]> = Vec::new(); let mut s0 = 0; for (i, &x) in w.iter().enumerate() { if x == 0 { gs.push(&w[s0..i]); s0 = i + 1; } }
        let lines: Vec<String> = gs.par_iter().enumerate().filter(|(gi, _)| want.contains(&(g0 + *gi as u32))).map(|(gi, g)| { let n = g.len() / 2; let mut out = String::new();
            for k in 0..n { let (b, y) = (g[2 * k], g[2 * k + 1]); let s = tile_sum(b); if s < lo || s >= hi { continue; }
                let mut lg = 0u32; for d in 0..4 { if t.mv(b, d).0 != b { lg |= 1 << d; } }
                out += &format!("{} {} {k} {s} {} {lg} {:016x} {:016x}\n", g0 + gi as u32, won[gi] as u8, src(b), b, y); }
            out }).collect();
        for l in &lines { o.write_all(l.as_bytes()).unwrap(); } g0 += gs.len() as u32; eprintln!("decs: {tr}"); }
    eprintln!("decs: {g0} games");
}
/// dropstat maskplay MASK ENT N SEED P4 OUT NEXT (Lean 2026-11-27): play every entry board of ENT (u64) N times with the mask's
/// optimal moves (the first allowed; any legal move where the mask holds no row: all moves equal or a lost board), spawns with a 4
/// at rate P4, until the 2048 appears (end board: that afterstate with one more spawn), no legal move, or a board off the mask's
/// list. End boards are "home" if the 16384 is in a corner and the 8192 beside it on the edge, else "away". Lines of OUT:
/// "entry rep outcome sum board in_next" (in_next: the end board is in NEXT's list); OUT.bin: the home end boards.
fn maskplay(a: &[String]) {
    use g2048::blku::tile_sum; let u = UMask::open(&a[2]); let nx = UMask::open(&a[8]); let t = Tables::new();
    let ent: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let (n, seed, p4): (usize, u64, f64) = (a[4].parse().unwrap(), a[5].parse().unwrap(), a[6].parse().unwrap());
    let nib = |b: u64, i: usize| (b >> (4 * i)) & 15;
    let spawn = |b: u64, r: &mut g2048::board::Rng| -> u64 { let e: Vec<usize> = (0..16).filter(|&i| nib(b, i) == 0).collect(); if e.is_empty() { return b; }
        let c = e[r.below(e.len() as u32) as usize]; let x = (r.next() >> 11) as f64 / (1u64 << 53) as f64; b | ((if x < p4 { 2u64 } else { 1 }) << (4 * c)) };
    let home = |b: u64| { let c14 = (0..16).find(|&i| nib(b, i) == 14); let c13 = (0..16).find(|&i| nib(b, i) == 13);
        match (c14, c13) { (Some(x), Some(y)) if [0, 3, 12, 15].contains(&x) => (x / 4).abs_diff(y / 4) + (x % 4).abs_diff(y % 4) == 1, _ => false } };
    let res: Vec<(usize, usize, u8, u64)> = (0..ent.len() * n).into_par_iter().map(|k| {
        let (i, r) = (k / n, k % n); let mut rng = g2048::board::Rng(seed ^ (k as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)); let mut b = ent[i];
        for _ in 0..4000 { let af: Vec<u64> = (0..4).map(|d| t.mv(b, d).0).collect(); let legal: Vec<usize> = (0..4).filter(|&d| af[d] != b).collect();
            if legal.is_empty() { return (i, r, 0u8, b); }
            let d = match u.advise(b, |d| af[d]) { Some(m) => match (0..4).find(|&d| m[d]) { Some(d) => d, None => legal[0] },
                None => if u.t.locate(b).is_some() { legal[0] } else { return (i, r, 1u8, b); } };
            let y = af[d]; if (0..16).any(|c| nib(y, c) == 11) { let z = spawn(y, &mut rng); return (i, r, if home(z) { 3 } else { 2 }, z); }
            b = spawn(y, &mut rng); }
        (i, r, 4u8, b) }).collect();
    let nm = ["dead", "off", "away", "home", "long"]; let mut o = String::new(); let mut hb: Vec<u8> = Vec::new(); let mut c = [0usize; 5]; let (mut hin, mut ain) = (0usize, 0usize);
    for &(i, r, x, b) in &res { let inn = (x >= 2 && x <= 3) && nx.t.locate(b).is_some(); c[x as usize] += 1; if x == 3 { hb.extend_from_slice(&b.to_le_bytes()); hin += inn as usize; } if x == 2 { ain += inn as usize; }
        o += &format!("{i} {r} {} {} {:016x} {}\n", nm[x as usize], tile_sum(b), b, inn as u8); }
    std::fs::write(&a[7], o).unwrap(); std::fs::write(format!("{}.bin", a[7]), hb).unwrap(); let tot = res.len() as f64;
    println!("{}: {} plays; home {:.5} (in the next list {:.5} of them), away {:.5} (in the next list {:.5}), dead {:.5}, off the list {:.5}, long {}",
        a[2], res.len(), c[3] as f64 / tot, hin as f64 / c[3].max(1) as f64, c[2] as f64 / tot, ain as f64 / c[2].max(1) as f64, c[0] as f64 / tot, c[1] as f64 / tot, c[4]);
}

/// dropstat rulecov MASK LO HI -- TRACE.tr ... (Lean 2026-11-27): how much of an exact table's advice a list rule gives without the
/// masks. On every traced board with LO <= tile sum < HI that the table holds: the kind of each legal move from the arrangement list
/// alone (T: makes the target or the doubled cascade; X: leaves the list; Z: inside the list but beyond its caps; I: inside), the
/// default set D (the T moves if any, else the I moves, else every legal move), and the table's allowed set M (every legal move when
/// the table stores no row). Counted per visit and per distinct board: D = M (the rule gives the table's set), D inside M (every rule
/// move is allowed), M inside D (the table chooses among the rule's moves: a store must keep the board), other.
fn rulecov(a: &[String]) {
    use g2048::blku::{doubled_t, tile_sum}; use std::collections::HashMap;
    let u = UMask::open(&a[2]); let t = Tables::new(); let (lo, hi): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap()); let k = a.iter().position(|x| x == "--").unwrap();
    let has = |b: u64, v: u64| (0..16).any(|i| (b >> (4 * i)) & 15 == v);
    // class: 0 forced (one legal move), 1 D = M with a T move, 2 D = M one inside move, 3 D = M several inside moves, 4 D = M no inside move,
    // 5 D inside M (strictly), 6 M inside D (strictly), 7 other
    let nm = ["one legal move", "D = M, target move", "D = M, one inside move", "D = M, several inside moves", "D = M, no inside move", "D strictly inside M", "M strictly inside D (table chooses)", "other"];
    let mut vis = [0u64; 8]; let mut dist: HashMap<u64, u8> = HashMap::new(); let mut band: HashMap<u64, [u64; 8]> = HashMap::new(); let (mut ngames, mut nout) = (0u64, 0u64);
    let mut m6: HashMap<(u32, u32), u64> = HashMap::new();
    for tr in &a[k + 1..] {
        let d: Vec<u64> = std::fs::read(tr).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); let mut cur: Vec<u64> = Vec::new();
        for &x in &d { if x != 0 { cur.push(x); continue; } ngames += 1;
            for w in cur.chunks_exact(2) { let b = w[0]; let s = tile_sum(b); if s < lo || s >= hi { continue; } let r = u.t.reg_of(s);
                if !u.t.find(b, r).map_or(false, |(f, _, _)| u.t.layer(f, s).is_some()) { nout += 1; continue; }
                let (mut l, mut tm, mut im) = (0u8, 0u8, 0u8);
                for dd in 0..4 { let y = t.mv(b, dd).0; if y == b { continue; } l |= 1 << dd;
                    if has(y, u.t.target) || (u.t.dup > 0 && doubled_t(y, u.t.dup, u.t.target)) { tm |= 1 << dd; }
                    else if let Some((f2, _, _)) = u.t.find(y, r) { if u.t.layer(f2, s).is_some() { im |= 1 << dd; } } }
                let dset = if tm != 0 { tm } else if im != 0 { im } else { l };
                let m = u.advise(b, |dd| t.mv(b, dd).0).map_or(l, |mm| (0..4).fold(0u8, |acc, dd| acc | ((mm[dd] as u8) << dd)));
                let c: u8 = if l.count_ones() == 1 { 0 } else if dset == m { if tm != 0 { 1 } else if im == 0 { 4 } else if im.count_ones() == 1 { 2 } else { 3 } }
                    else if dset & !m == 0 { 5 } else if m & !dset == 0 { 6 } else { 7 };
                vis[c as usize] += 1; dist.insert(b, c); band.entry(s / 128 * 128).or_insert([0; 8])[c as usize] += 1;
                if c == 6 { *m6.entry((dset.count_ones(), m.count_ones())).or_insert(0) += 1; } }
            cur.clear(); } }
    let tot: u64 = vis.iter().sum(); let mut dc = [0u64; 8]; for (_, &c) in &dist { dc[c as usize] += 1; } let dt: u64 = dc.iter().sum();
    println!("{}: {ngames} games, {tot} visits of held boards in {lo}..{hi} ({nout} visits not held), {dt} distinct boards", a[2]);
    for c in 0..8 { println!("  {:36}: visits {:.4} ({}), distinct boards {:.4} ({})", nm[c], vis[c] as f64 / tot.max(1) as f64, vis[c], dc[c] as f64 / dt.max(1) as f64, dc[c]); }
    let need = |v: &[u64; 8]| v[6] + v[7]; println!("  a store of exceptions keeps the boards where the table chooses or differs: visits {:.4}, distinct {:.4}; rule moves all allowed (D inside M): visits {:.4}", need(&vis) as f64 / tot.max(1) as f64, need(&dc) as f64 / dt.max(1) as f64, (tot - need(&vis)) as f64 / tot.max(1) as f64);
    let mut ks: Vec<&(u32, u32)> = m6.keys().collect(); ks.sort(); println!("  table chooses: (rule moves, table moves) visits: {}", ks.iter().map(|k| format!("{:?}: {}", k, m6[k])).collect::<Vec<_>>().join(", "));
    let mut bs: Vec<&u64> = band.keys().collect(); bs.sort(); for b in bs { let v = &band[b]; let n: u64 = v.iter().sum(); println!("  tile sum {b}-{}: {n} visits, exceptions {:.4}, forced {:.4}, one inside move {:.4}, several inside and the table agrees {:.4}", b + 127, need(v) as f64 / n as f64, v[0] as f64 / n as f64, v[2] as f64 / n as f64, v[3] as f64 / n as f64); }
}

/// dropstat inlist MASK POOL (Lean 2026-11-27): the share of the boards of POOL (u64) that the table holds (arrangement listed and
/// layer present), by band of 256 of the tile sum from the table's first sum.
fn inlist(a: &[String]) {
    use g2048::blku::tile_sum; let u = UMask::open(&a[2]);
    let bs: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let mut band: std::collections::BTreeMap<u64, (u64, u64)> = Default::default(); let (mut n, mut h) = (0u64, 0u64);
    for &b in &bs { if b == 0 { continue; } let s = tile_sum(b); let held = u.t.find(b, u.t.reg_of(s)).map_or(false, |(f, _, _)| u.t.layer(f, s).is_some());
        let e = band.entry(s / 256 * 256).or_insert((0, 0)); e.0 += 1; e.1 += held as u64; n += 1; h += held as u64; }
    println!("{} holds {h} of {n} boards of {} ({:.4}); by tile sum: {}", a[2], a[3], h as f64 / n.max(1) as f64, band.iter().filter(|(_, v)| v.1 > 0 || v.0 > 200).map(|(k, v)| format!("{k}: {:.3} of {}", v.1 as f64 / v.0 as f64, v.0)).collect::<Vec<_>>().join(", "));
}

/// dropstat ruledump MASK LO HI OUT -- TRACE.tr ... (Lean 2026-11-27): for a rule fit. Every traced board with LO <= tile sum < HI
/// that the table holds, turned into the table's frame: 16-byte records (u64 turned board, u16 family, u16 arrangement, u8 legal moves,
/// u8 moves that stay inside the list or make the target, u8 the table's allowed moves, u8 game number mod 256); bits 0..3 = left,
/// right, up, down on the turned board.
fn ruledump(a: &[String]) {
    use g2048::blku::{doubled_t, tile_sum}; use g2048::blkt::fsym; use std::io::Write;
    let u = UMask::open(&a[2]); let t = Tables::new(); let (lo, hi): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap()); let k = a.iter().position(|x| x == "--").unwrap();
    let has = |b: u64, v: u64| (0..16).any(|i| (b >> (4 * i)) & 15 == v);
    let mut o = std::io::BufWriter::new(std::fs::File::create(&a[5]).unwrap()); let (mut n, mut ng) = (0u64, 0u64);
    for tr in &a[k + 1..] {
        let d: Vec<u64> = std::fs::read(tr).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); let mut cur: Vec<u64> = Vec::new();
        for &x in &d { if x != 0 { cur.push(x); continue; } ng += 1;
            for w in cur.chunks_exact(2) { let b = w[0]; let s = tile_sum(b); if s < lo || s >= hi { continue; } let r = u.t.reg_of(s);
                let Some((_, f, _, j, _, turn)) = u.t.locate(b) else { continue; }; let tb = if turn == 0 { b } else { fsym(b, turn) };
                let (mut l, mut im) = (0u8, 0u8);
                for dd in 0..4 { let y = t.mv(tb, dd).0; if y == tb { continue; } l |= 1 << dd;
                    if has(y, u.t.target) || (u.t.dup > 0 && doubled_t(y, u.t.dup, u.t.target)) { im |= 1 << dd; }
                    else if let Some((f2, _, _)) = u.t.find(y, r) { if u.t.layer(f2, s).is_some() { im |= 1 << dd; } } }
                let m = u.advise(tb, |dd| t.mv(tb, dd).0).map_or(l, |mm| (0..4).fold(0u8, |acc, dd| acc | ((mm[dd] as u8) << dd)));
                o.write_all(&tb.to_le_bytes()).unwrap(); o.write_all(&(f as u16).to_le_bytes()).unwrap(); o.write_all(&(j as u16).to_le_bytes()).unwrap(); o.write_all(&[l, im, m, (ng % 256) as u8]).unwrap(); n += 1; }
            cur.clear(); } }
    println!("{}: {n} records from {ng} games into {}", a[2], a[5]);
}

/// dropstat maskrun MASK ENT N SEED P4 OUT (Lean 2026-11-27): play every entry board of ENT (u64) N times with the mask's optimal
/// moves to the table's own end, spawns with a 4 at rate P4. Outcomes: won (the target made or the doubled cascade), dead (no legal
/// move), off (the board is not in the table's list: the last move left it), long. Lines of OUT: "entry rep outcome sum board".
fn maskrun(a: &[String]) {
    use g2048::blku::{doubled_t, tile_sum}; let u = UMask::open(&a[2]); let t = Tables::new();
    let ent: Vec<u64> = std::fs::read(&a[3]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let (n, seed, p4): (usize, u64, f64) = (a[4].parse().unwrap(), a[5].parse().unwrap(), a[6].parse().unwrap());
    let nib = |b: u64, i: usize| (b >> (4 * i)) & 15; let has = |b: u64, v: u64| (0..16).any(|i| (b >> (4 * i)) & 15 == v);
    let spawn = |b: u64, r: &mut g2048::board::Rng| -> u64 { let e: Vec<usize> = (0..16).filter(|&i| nib(b, i) == 0).collect(); if e.is_empty() { return b; }
        let c = e[r.below(e.len() as u32) as usize]; let x = (r.next() >> 11) as f64 / (1u64 << 53) as f64; b | ((if x < p4 { 2u64 } else { 1 }) << (4 * c)) };
    let res: Vec<(usize, usize, u8, u64)> = (0..ent.len() * n).into_par_iter().map(|k| {
        let (i, r) = (k / n, k % n); let mut rng = g2048::board::Rng(seed ^ (k as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)); let mut b = ent[i];
        for _ in 0..20000 { let af: Vec<u64> = (0..4).map(|d| t.mv(b, d).0).collect(); let legal: Vec<usize> = (0..4).filter(|&d| af[d] != b).collect();
            if legal.is_empty() { return (i, r, 0u8, b); }
            if u.t.locate(b).is_none() { return (i, r, 1u8, b); }
            let d = match u.advise(b, |d| af[d]) { Some(m) => (0..4).find(|&d| m[d]).unwrap_or(legal[0]), None => legal[0] };
            let y = af[d]; if has(y, u.t.target) || (u.t.dup > 0 && doubled_t(y, u.t.dup, u.t.target)) { return (i, r, 2u8, y); }
            b = spawn(y, &mut rng); }
        (i, r, 3u8, b) }).collect();
    let nm = ["dead", "off", "won", "long"]; let mut o = String::new(); let mut c = [0usize; 4]; let mut first_off = 0usize;
    for &(i, r, x, b) in &res { c[x as usize] += 1; if x == 1 && b == ent[i] { first_off += 1; } o += &format!("{i} {r} {} {} {:016x}\n", nm[x as usize], tile_sum(b), b); }
    std::fs::write(&a[7], o).unwrap(); let tot = res.len() as f64;
    println!("{}: {} plays from {} entries; won {:.5}, dead {:.5}, off the list {:.5} (the entry itself off the list {:.5}), long {}", a[2], res.len(), ent.len(), c[2] as f64 / tot, c[0] as f64 / tot, c[1] as f64 / tot, first_off as f64 / tot, c[3]);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map_or(false, |x| x == "maskplay") { return maskplay(&a); }
    if a.get(1).map_or(false, |x| x == "maskrun") { return maskrun(&a); }
    if a.get(1).map_or(false, |x| x == "ruledump") { return ruledump(&a); }
    if a.get(1).map_or(false, |x| x == "inlist") { return inlist(&a); }
    if a.get(1).map_or(false, |x| x == "rulecov") { return rulecov(&a); }
    if a.get(1).map_or(false, |x| x == "mcheck") { return mcheck(&a); }
    if a.get(1).map_or(false, |x| x == "trace") { return trace(&a); }
    if a.get(1).map_or(false, |x| x == "merge") { return merge(&a); }
    if a.get(1).map_or(false, |x| x == "probe") { return probe(&a); }
    if a.get(1).map_or(false, |x| x == "exitpipe") { return exitpipe(&a); }
    if a.get(1).map_or(false, |x| x == "splice") { return splice(&a); }
    if a.get(1).map_or(false, |x| x == "exitset") { return exitset(&a); }
    if a.get(1).map_or(false, |x| x == "trace2") { return trace2(&a); }
    if a.get(1).map_or(false, |x| x == "sqexit") { return sqexit(&a); }
    if a.get(1).map_or(false, |x| x == "sqexit2") { return sqexit2(&a); }
    if a.get(1).map_or(false, |x| x == "rowbreak") { return rowbreak(&a); }
    if a.get(1).map_or(false, |x| x == "rowdec") { return rowdec(&a); }
    if a.get(1).map_or(false, |x| x == "handoff") { return handoff(&a); }
    if a.get(1).map_or(false, |x| x == "hoprobe") { return hoprobe(&a); }
    if a.get(1).map_or(false, |x| x == "afters") { return afters(&a); }
    if a.get(1).map_or(false, |x| x == "maskat") { return maskat(&a); }
    if a.get(1).map_or(false, |x| x == "cleave") { return cleave(&a); }
    if a.get(1).map_or(false, |x| x == "cleaves") { return cleaves(&a); }
    if a.get(1).map_or(false, |x| x == "winfeat") { return winfeat(&a); }
    if a.get(1).map_or(false, |x| x == "decs") { return decs(&a); }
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
