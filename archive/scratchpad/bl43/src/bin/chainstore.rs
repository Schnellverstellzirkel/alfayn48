//! chainstore (architecture agent, 2026-11-24): builder, check and lookup times of the play-time chain store (src/chainstore.rs).
//!   chainstore build OUT KEEP_PATTERN BAG_PATTERN [opts]    writes the store
//!   chainstore check STORE KEEP_PATTERN BAG_PATTERN [opts]  every child of every root: the store's value against data's repr_store2ply read
//!                                                          (its HashMaps and code, copied), the move chosen on each, then lookup times
//! KEEP_PATTERN, BAG_PATTERN: paths with {L}, repr_store2ply's formats (keep: 16-byte records, u64 canonical board, f32 value or NaN, f32 mass;
//! bag: 24-byte records, u64 canonical arrangement, u64 counts, f32 mean, u32 states).
//! opts: --code u12|u14|u16|f32 (default u12, data's choice; u14 and u16 keep 18 and 16 fingerprint bits in the same u32); --d d (Lean's d, a gap board with G - j <= d is near the chain; data's S2P_D is d - 1; default 0 =
//! none); --cut CUT_PATTERN (data's S2P_CUT: the arm's boards, values joined by key from KEEP; default the base: records with mass > 0);
//! --lab G0 NSCALES (minitail's scheme, build only); --synth (values from a hash of the key, 1% NaN, for files not solved yet; a missing
//! bag file is made from the classes of the kept boards); --roots N (check: at most N roots a level, evenly spread).
use g2048::{blku::doubled_t, board::Tables, chainstore::*};
use std::collections::HashMap;
use std::time::Instant;

struct Opt { code: u32, d: u32, cut: Option<String>, lab: Option<(u32, usize)>, synth: bool, roots: usize }
fn opts(a: &[String]) -> Opt { let mut o = Opt { code: 12, d: 0, cut: None, lab: None, synth: false, roots: usize::MAX }; let mut i = 0;
    while i < a.len() { match a[i].as_str() { "--code" => { o.code = match a[i + 1].as_str() { "f32" => 1, "u12" => 12, "u14" => 14, "u16" => 16, "m4" => 4, x => panic!("--code {x}") }; i += 1; } "--d" => { o.d = a[i + 1].parse().unwrap(); i += 1; }
        "--cut" => { o.cut = Some(a[i + 1].clone()); i += 1; } "--lab" => { o.lab = Some((a[i + 1].parse().unwrap(), a[i + 2].parse().unwrap())); i += 2; }
        "--synth" => o.synth = true, "--roots" => { o.roots = a[i + 1].parse().unwrap(); i += 1; } x => panic!("unknown option {x}") } i += 1; } o }
fn synth(k: u64) -> f32 { if mix(k ^ 99) % 100 == 0 { f32::NAN } else { (mix(k ^ 77) >> 40) as f32 / 16777216.0 } }
/// per level: the selected boards with their values (NaN kept, as repr_store2ply keeps them), the roots (board, mass), the bag
struct Lv { present: bool, keep: HashMap<u64, f32>, roots: Vec<(u64, f32)>, bag: HashMap<(u64, u64), f32> }
fn read_levels(kp: &str, bp: &str, o: &Opt) -> Vec<Lv> {
    let ns = o.lab.map_or(6, |x| x.1); let g0 = o.lab.map_or(8, |x| x.0);
    let rd = |r: &[u8]| (u64::from_le_bytes(r[0..8].try_into().unwrap()), f32::from_le_bytes(r[8..12].try_into().unwrap()), f32::from_le_bytes(r[12..16].try_into().unwrap()));
    (0..ns).map(|l| { let mut lv = Lv { present: false, keep: HashMap::new(), roots: Vec::new(), bag: HashMap::new() };
        if let Ok(raw) = std::fs::read(kp.replace("{L}", &l.to_string())) { lv.present = true;
            let val = |k: u64, v: f32| if o.synth { synth(k) } else { v };
            match &o.cut { None => { for r in raw.chunks_exact(16) { let (k, v, w) = rd(r); if w > 0.0 { let v = val(k, v); lv.keep.insert(k, v); if !v.is_nan() { lv.roots.push((k, w)); } } } }
                Some(cp) => { let mut uv = HashMap::new(); for r in raw.chunks_exact(16) { let (k, v, _) = rd(r); uv.insert(k, val(k, v)); }
                    if let Ok(cr) = std::fs::read(cp.replace("{L}", &l.to_string())) { for r in cr.chunks_exact(16) { let (k, _, w) = rd(r); let v = *uv.get(&k).unwrap_or(&f32::NAN);
                        lv.keep.insert(k, v); if !v.is_nan() { lv.roots.push((k, w)); } } } } } }
        match std::fs::read(bp.replace("{L}", &l.to_string())) {
            Ok(raw) => { for r in raw.chunks_exact(24) { lv.bag.insert((u64::from_le_bytes(r[0..8].try_into().unwrap()), u64::from_le_bytes(r[8..16].try_into().unwrap())), f32::from_le_bytes(r[16..20].try_into().unwrap())); } }
            Err(_) if o.synth && o.lab.is_none() => { let g = g0 - l as u32; let mut m: HashMap<(u64, u64), (f64, u64)> = HashMap::new();
                for (&k, &v) in &lv.keep { if v.is_nan() { continue; } let e = m.entry(bagkey_full(k, g)).or_insert((0.0, 0)); e.0 += v as f64; e.1 += 1; }
                lv.bag = m.into_iter().map(|(k, (s, c))| (k, (s / c as f64) as f32)).collect(); }
            Err(_) => {} }
        lv.roots.sort_unstable_by_key(|x| x.0);
        println!("level {l}: {} {}, {} selected boards ({} with a value), {} bag classes", kp.replace("{L}", &l.to_string()), if lv.present { "read" } else { "missing" },
            lv.keep.len(), lv.roots.len(), lv.bag.len());
        lv }).collect() }

// data's repr_store2ply read, copied (canon through blkt::fsym, the dead test through the move tables at every level)
fn canon_ref(b: u64) -> u64 { (0..8).map(|s| g2048::blkt::fsym(b, s)).min().unwrap() }
fn nogap(b: u64, g: u64) -> Option<u64> { let mut p = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= 1 && e < g { p |= 1 << e; } } (1..g).find(|&j| p >> j & 1 == 0) }
fn shift_ref(b: u64, j: u64) -> u64 { let mut o = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; o |= (if e > j { e - 1 } else { e }) << (4 * i); } o }
fn bagkey_ref(b: u64, g: u64) -> (u64, u64) { let mut arr = 0u64; let mut cnt = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= g { arr |= e << (4 * i); } else { cnt += 1 << (4 * e); } } (canon_ref(arr), cnt) }
fn child_ref(lv: &[Lv], t: &Tables, c: u64, l: usize, d: Option<u64>, q: &dyn Fn(f32) -> f32) -> f32 {
    let mut b = c; let mut l = l;
    loop { if l > 5 || !lv[l].present { return 0.0; }
        let g = 8 - l as u64; if (0..4).all(|d| t.mv(b, d).0 == b) { return 0.0; }
        match nogap(b, g) { None => { let k = canon_ref(b); if let Some(&v) = lv[l].keep.get(&k) { if !v.is_nan() { return q(v); } }
                if let Some(&v) = lv[l].bag.get(&bagkey_ref(b, g)) { return q(v); } return 0.0; }
            Some(j) => { if l == 5 || d.map_or(false, |d| j + 1 + d >= g) { if let Some(&v) = lv[l].keep.get(&canon_ref(b)) { if !v.is_nan() { return q(v); } } }
                b = shift_ref(b, j); l += 1; } } } }
/// the children of a root: per move, None when the afterstate wins, else the (child, spawn weight) list
fn children(t: &Tables, b: u64, l: usize) -> [Option<Vec<(u64, f64)>>; 4] { let (target, dup) = (15 - l as u64, 10 - l as u64);
    std::array::from_fn(|d| { let a = t.mv(b, d).0; if a == b { return Some(Vec::new()); }
        if (0..16).any(|i| (a >> (4 * i)) & 15 == target) || doubled_t(a, dup, target) { return None; }
        let ne = (0..16).filter(|&i| (a >> (4 * i)) & 15 == 0).count() as f64; let mut v = Vec::new();
        for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; } for (tile, p) in [(1u64, 0.9), (2u64, 0.1)] { v.push((a | tile << (4 * i), p / ne)); } } Some(v) }) }
fn argmax(v: &[f64; 4]) -> usize { let mut b = 0; for d in 1..4 { if v[d] > v[b] { b = d; } } b }
fn ns(t0: Instant, n: usize) -> f64 { t0.elapsed().as_nanos() as f64 / n as f64 }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        // maskbuild OUT FILE (architecture agent 2026-11-25): a mask store (code m4: 4-bit mask as the value mask/15, 28-bit fingerprint, one
        // scale) from 9-byte little-endian records (u64 canonical board, u8 mask of allowed moves in that board's frame, 1 to 14)
        "maskbuild" => { let t0 = Instant::now(); let raw = std::fs::read(&a[3]).unwrap(); assert!(raw.len() % 9 == 0, "{}: not 9-byte records", a[3]);
            let keep: Vec<(u64, f32)> = raw.chunks_exact(9).map(|r| { let m = r[8]; assert!(m >= 1 && m <= 14, "mask {m}"); (u64::from_le_bytes(r[0..8].try_into().unwrap()), m as f32 / 15.0) }).collect(); drop(raw);
            let n0 = keep.len(); let st = ChainStore::build(0, 8, 8, 4, vec![ScaleIn { present: true, keep, bag: Vec::new() }]); st.save(&a[2]).unwrap();
            let (kb, _, n) = st.bytes(); assert!(n == n0, "{n0} records, {n} boards: a key twice");
            for (k, m) in std::fs::read(&a[3]).unwrap().chunks_exact(9).take(1000).map(|r| (u64::from_le_bytes(r[0..8].try_into().unwrap()), r[8])) { assert!((st.sc[0].get(k).unwrap() * 15.0).round() as u8 == m, "read back"); }
            println!("mask store {}: {n} boards, {kb} bytes ({:.3} a board), first 1000 read back; built in {:.1} s", a[2], kb as f64 / n as f64, t0.elapsed().as_secs_f64()); }
        "build" => { let o = opts(&a[5..]); let t0 = Instant::now(); let lv = read_levels(&a[3], &a[4], &o);
            let ins: Vec<ScaleIn> = lv.into_iter().map(|l| ScaleIn { present: l.present, keep: l.keep.into_iter().collect(), bag: l.bag.into_iter().map(|((k1, k2), v)| (k1, k2, v)).collect() }).collect();
            let (scheme, g0) = match o.lab { Some((g0, _)) => (1, g0), None => (0, 8) };
            let st = ChainStore::build(scheme, g0, o.d, o.code, ins); st.save(&a[2]).unwrap();
            let (kb, bb, n) = st.bytes(); let fl = std::fs::metadata(&a[2]).unwrap().len();
            for (l, s) in st.sc.iter().enumerate() { let (x, y) = s.bytes(); println!("scale {l} (G {}): {} boards, {} hash levels, {:.3} bits a board for the hash, {:.3} bytes a board in all; bag {} slots {} bytes",
                s.g, s.mph.n, s.mph.lv.len(), 8.0 * s.mph.bytes() as f64 / s.mph.n.max(1) as f64, x as f64 / s.mph.n.max(1) as f64, s.bag.len(), y); }
            println!("store {}: {} boards, {} bytes of keys and values ({:.3} a board), {} bytes of bags, file {} bytes; built in {:.1} s", a[2], n, kb, kb as f64 / n as f64, bb, fl, t0.elapsed().as_secs_f64()); }
        "check" => { let o = opts(&a[5..]); let st = ChainStore::load(&a[2]).unwrap(); let lv = read_levels(&a[3], &a[4], &o); let t = Tables::new();
            assert!(o.lab.is_none(), "check reads the full scheme"); assert_eq!(st.d, o.d, "the store was built with --d {}", st.d);
            let dref = if o.d == 0 { None } else { Some(o.d as u64 - 1) };
            let vb = code_bits(st.code); let q: Box<dyn Fn(f32) -> f32> = if vb > 0 { Box::new(move |v: f32| dqb(qb(v, vb), vb)) } else { Box::new(|v: f32| v) };
            // equality on every child of the roots, and the move chosen
            let (mut reads, mut diff, mut dec, mut decdiff, mut maxd) = (0u64, 0u64, 0u64, 0u64, 0f64); let (mut m2d, mut m2m) = (0u64, 0u64); let mut sample: Vec<(u64, u8)> = Vec::new(); let t0 = Instant::now();
            for l in 0..lv.len() { let r = &lv[l].roots; let step = (r.len() / o.roots.min(r.len()).max(1)).max(1); let (mut rl, mut dl) = (0u64, 0u64);
                for (ri, &(b, _)) in r.iter().enumerate().step_by(step) { let ch = children(&t, b, l); let (mut qa, mut qb) = ([-1f64; 4], [-1f64; 4]);
                    for d in 0..4 { match &ch[d] { None => { qa[d] = 1.0; qb[d] = 1.0; } Some(v) if v.is_empty() => {}
                        Some(v) => { let (mut sa, mut sb) = (0f64, 0f64); for &(c, p) in v { let x = child_ref(&lv, &t, c, l, dref, q.as_ref()); let y = st.leaf(c, l); reads += 1; rl += 1;
                            if x.to_bits() != y.to_bits() { diff += 1; dl += 1; maxd = maxd.max((x - y).abs() as f64); if diff <= 5 { println!("  differs: level {l} child {c:016x}: repr {x} store {y}"); } }
                            sa += p * x as f64; sb += p * y as f64; if (ri / step) % 4 == 0 && sample.len() < 4_000_000 { sample.push((c, l as u8)); } } qa[d] = sa; qb[d] = sb; } } }
                    if qa.iter().any(|&x| x >= 0.0) { dec += 1; if argmax(&qa) != argmax(&qb) { decdiff += 1; } }
                    // the play read (ChainStore::moves2, as the luck advisor calls it) must give the same sums as this loop
                    let (qm, _) = st.moves2(b, l, |x, d| t.mv(x, d).0); if (0..4).any(|d| qm[d].to_bits() != qb[d].to_bits()) { m2d += 1; } if argmax(&qm) != argmax(&qb) { m2m += 1; } }
                println!("level {l}: {rl} child reads, {dl} differ"); }
            println!("check: {reads} child reads, {diff} differ from repr_store2ply's read (largest {maxd:.3e}); {dec} decisions, {decdiff} with another move; {:.0} s", t0.elapsed().as_secs_f64());
            println!("moves2 (the play read): {m2d} roots with a move value other than the store's sums, {m2m} with another move");
            // lookup times, one thread: leaf on children in a shuffled order, then the raw store reads
            let mut rng = 0x1234_5678u64; let mut nx = || { rng = mix(rng.wrapping_add(SEEDX)); rng };
            for i in (1..sample.len()).rev() { let j = (nx() % (i as u64 + 1)) as usize; sample.swap(i, j); }
            let n = sample.len(); let mut acc = 0f64;
            let t1 = Instant::now(); for &(c, l) in &sample { acc += st.leaf(c, l as usize) as f64; } let leaf_ns = ns(t1, n);
            let t1 = Instant::now(); for &(c, l) in &sample[..n.min(1_000_000)] { acc += child_ref(&lv, &t, c, l as usize, dref, q.as_ref()) as f64; } let ref_ns = ns(t1, n.min(1_000_000));
            let w = &sample[..n.min(4096)]; let t1 = Instant::now(); for _ in 0..200 { for &(c, l) in w { acc += st.leaf(c, l as usize) as f64; } } let warm_ns = ns(t1, 200 * w.len());
            let t1 = Instant::now(); for &(c, _) in &sample { acc += canon8(c) as f64; } let canon_ns = ns(t1, n);
            let mut keys: Vec<(u64, u8)> = Vec::new(); for (l, s) in lv.iter().enumerate() { for (&k, &v) in &s.keep { if !v.is_nan() { keys.push((k, l as u8)); } } }
            for i in (1..keys.len()).rev() { let j = (nx() % (i as u64 + 1)) as usize; keys.swap(i, j); } let nk = keys.len();
            let t1 = Instant::now(); let mut hit = 0usize; for &(k, l) in &keys { if let Some(v) = st.sc[l as usize].get(k) { hit += 1; acc += v as f64; } } let get_ns = ns(t1, nk);
            let wk = &keys[..nk.min(4096)]; let t1 = Instant::now(); for _ in 0..200 { for &(k, l) in wk { if let Some(v) = st.sc[l as usize].get(k) { acc += v as f64; } } } let getw_ns = ns(t1, 200 * wk.len());
            let non: Vec<(u64, u8)> = keys.iter().map(|&(k, l)| (k ^ (1u64 << (4 * (nx() % 16))), l)).filter(|&(k, l)| !lv[l as usize].keep.contains_key(&k)).collect(); let mut fpos = 0usize;
            let t1 = Instant::now(); for &(k, l) in &non { if let Some(v) = st.sc[l as usize].get(k) { fpos += 1; acc += v as f64; } } let non_ns = ns(t1, non.len()); let nk2 = non.len();
            // the leaves of one search node: all children of a root (four moves), roots in random order; scalar against batched
            let mut rs: Vec<(u64, usize)> = Vec::new(); for (l, x) in lv.iter().enumerate() { let step = (x.roots.len() / 20000).max(1); for &(b, _) in x.roots.iter().step_by(step) { rs.push((b, l)); } }
            for i in (1..rs.len()).rev() { let j = (nx() % (i as u64 + 1)) as usize; rs.swap(i, j); }
            let (mut flat, mut grp): (Vec<u64>, Vec<(usize, usize, usize)>) = (Vec::new(), Vec::new());
            for &(b, l) in &rs { let o = flat.len(); for c in children(&t, b, l).into_iter().flatten() { for (x, _) in c { flat.push(x); } } grp.push((o, flat.len() - o, l)); }
            let nf = flat.len(); let (mut o0, mut o1, mut o2) = (vec![0f32; nf], vec![0f32; nf], vec![0f32; nf]);
            let t1 = Instant::now(); for &(o, n, l) in &grp { for i in o..o + n { o0[i] = st.leaf(flat[i], l); } } let sc_ns = ns(t1, nf);
            let mut bad = 0usize; let mut line = format!("search-node batches: {} roots, {nf} leaves ({:.1} a node): leaf one by one {sc_ns:.1} ns; batched, prefetched hash levels and bag:", grp.len(), nf as f64 / grp.len() as f64);
            macro_rules! arm { ($pf:literal, $bp:literal) => { let t1 = Instant::now(); for &(o, n, l) in &grp { st.leaf_batch::<$pf, $bp>(&flat[o..o + n], l, &mut o1[o..o + n]); }
                line += &format!(" {}{} {:.1}", $pf, if $bp { "+bag" } else { "" }, ns(t1, nf)); bad += (0..nf).filter(|&i| o0[i].to_bits() != o1[i].to_bits()).count(); } }
            arm!(1, false); arm!(2, false); arm!(3, false); arm!(2, true); arm!(3, true); arm!(4, true); arm!(2, false); arm!(3, true);
            println!("{line} ns a leaf; {bad} batched values differ"); let _ = &mut o2;
            println!("times, one thread: leaf {leaf_ns:.1} ns on {n} children in random order ({warm_ns:.1} ns on 4,096 in cache), repr_store2ply's read {ref_ns:.1} ns, canon8 {canon_ns:.1} ns");
            println!("  store read alone: {get_ns:.1} ns a member board in random order over {nk} ({hit} found), {getw_ns:.1} ns on 4,096 in cache; {non_ns:.1} ns a board one tile away (non-member test included), {fpos} false reads of {nk2} ({:.2e}) [{acc:.1}]", fpos as f64 / nk2 as f64); }
        "selftest" => { let t = Tables::new(); let mut x = 0x5eed_u64; let mut bad = [0u64; 5]; let n = 2_000_000;
            for i in 0..n { x = mix(x.wrapping_add(SEEDX)); // boards with small tiles and empty cells, some with no empty cell
                let mut b = 0u64; for c in 0..16 { let r = mix(x ^ c as u64); let e = if i % 3 == 0 { 1 + r % 9 } else { r % 10 }; b |= (e & 15) << (4 * c); }
                let dead = (0..4).all(|d| t.mv(b, d).0 == b); if dead == has_move(b) { bad[0] += 1; }
                if canon8(b) != canon_ref(b) { bad[1] += 1; }
                for g in 3..9u32 { let j = lowest_missing(b, g); let jr = nogap(b, g as u64).unwrap_or(0) as u32; if j != jr { bad[2] += 1; }
                    if j > 0 && shift(b, j) != shift_ref(b, j as u64) { bad[3] += 1; } if bagkey_full(b, g) != bagkey_ref(b, g as u64) { bad[4] += 1; } } }
            println!("selftest on {n} boards: has_move wrong {}, canon8 wrong {}, lowest_missing wrong {}, shift wrong {}, bag key wrong {}", bad[0], bad[1], bad[2], bad[3], bad[4]); }
        _ => panic!("chainstore build|check|selftest"),
    }
}
const SEEDX: u64 = 0x9e37_79b9_7f4a_7c15;
