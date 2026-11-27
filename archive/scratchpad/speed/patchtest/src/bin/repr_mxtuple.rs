//! repr_mxtuple (data agent, 2026-11-22): reads macroxue's tuple tables (tuple.h, Tuple10 and Tuple11 of the BIG_TUPLES build)
//! in their own file format, and measures what the lookup sees on trace boards. Read only: nothing is written to the tables.
//!
//!   repr_mxtuple scan FILE 10|11          entries, valid share, prob and move histograms, order-0 entropy of the used chunks
//!   repr_mxtuple trace FILE11 FILE10 LO HI TRACE...
//!                                         boards to move with tile sum in [LO, HI): share where Tuple11 or Tuple10 is regular
//!                                         (any of 8 symmetries), share with an entry, prob of the entry, and the same split for
//!                                         the games that die in the band
//!   repr_mxtuple bench TRACE LO HI        ns per board of the predicate forms (scalar port, row-max table form, A's far_excess)
//!
//! File format (array.h): a 4096-byte header (u64 element size, array size, chunk count, used chunk count), a bitmap of the used
//! chunks (one bit per 512 entries, padded to 4096 bytes), then the used chunks in order, 512 entries of 2 bytes each. An entry is a
//! TupleMove: move in bits 0-1, prob in bits 2-15 in units of 1/16000; prob above 16000 means not computed (the fill is 0xFFFF).
//! The index is a mixed-radix number over the small cells in cell order 0..15 (cell x + 4y, as our boards); the big cells of the
//! 3x2 block are not in the index at all.
use g2048::repr_trace::read_any;

extern "C" { fn mmap(a: *mut u8, l: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8; fn madvise(a: *mut u8, l: usize, adv: i32) -> i32; }

const R11: [u64; 16] = [1, 1, 1, 9, 1, 1, 10, 9, 9, 9, 9, 9, 8, 8, 8, 8];
const R10: [u64; 16] = [1, 1, 1, 10, 1, 1, 1, 9, 10, 9, 8, 8, 8, 8, 8, 8];

struct Tab { data: &'static [u16], pre: Vec<u32>, bits: Vec<u64>, n: u64 }
impl Tab {
    fn open(path: &str) -> Tab {
        let f = std::fs::File::open(path).unwrap(); let len = f.metadata().unwrap().len() as usize;
        let m = unsafe { mmap(std::ptr::null_mut(), len, 1, 2, std::os::unix::io::AsRawFd::as_raw_fd(&f), 0) }; assert!(m as isize != -1);
        unsafe { madvise(m, len, 1); } // random
        let h = unsafe { std::slice::from_raw_parts(m as *const u64, 4) }; assert_eq!(h[0], 2, "element size");
        let (n, nch, used) = (h[1], h[2] as usize, h[3] as usize);
        let bmb = ((nch + 7) / 8 + 4095) / 4096 * 4096;
        let bm = unsafe { std::slice::from_raw_parts(m.add(4096), (nch + 7) / 8) };
        let mut bits = vec![0u64; (nch + 63) / 64]; for (i, &b) in bm.iter().enumerate() { bits[i / 8] |= (b as u64) << (8 * (i % 8)); }
        let mut pre = Vec::with_capacity(bits.len()); let mut s = 0u32; for &w in &bits { pre.push(s); s += w.count_ones(); }
        assert_eq!(s as usize, used, "used chunks"); assert_eq!(4096 + bmb + used * 1024, len, "file length");
        let data = unsafe { std::slice::from_raw_parts(m.add(4096 + bmb) as *const u16, used * 512) };
        eprintln!("{path}: {n} entries, {nch} chunks, {used} used ({:.1}%), pointer array in macroxue {:.0} MB, prefix counts here {:.1} MB",
            100.0 * used as f64 / nch as f64, nch as f64 * 8e-6, (bits.len() * 12) as f64 * 1e-6);
        Tab { data, pre, bits, n }
    }
    fn get(&self, v: u64) -> Option<u16> { assert!(v < self.n); let c = (v / 512) as usize; let (w, b) = (c / 64, c % 64);
        if self.bits[w] >> b & 1 == 0 { return None; }
        let r = self.pre[w] as usize + (self.bits[w] & ((1u64 << b) - 1)).count_ones() as usize; Some(self.data[r * 512 + (v % 512) as usize]) }
}

#[inline] fn e(b: u64, i: usize) -> i32 { ((b >> (4 * i)) & 15) as i32 }
// board[x][y] of tuple.h = cell x + 4y
#[inline] fn bb(b: u64, x: usize, y: usize) -> i32 { e(b, x + 4 * y) }
fn reg11(b: u64) -> bool {
    let g = |x, y| bb(b, x, y);
    if g(0, 0) == 0 || g(1, 0) == 0 { return false; }
    if g(0, 0) == g(1, 0) || g(1, 0) == g(2, 0) { return false; }
    if g(0, 1) <= g(1, 1) || g(1, 1) <= g(2, 1) { return false; }
    if g(0, 0) == g(0, 1) || g(1, 0) == g(1, 1) || g(2, 0) <= g(2, 1) || g(1, 1) == g(2, 0) { return false; }
    let a = 9.min(g(1, 1).min(g(2, 0)));
    if g(2, 1) > 9 || g(3, 0) > a - 1 || g(3, 1) > a - 1 { return false; }
    for x in 0..4 { if g(x, 2) > a - 1 || g(x, 3) > a - 2 { return false; } }
    true }
fn goal11(b: u64) -> bool {
    let g = |x, y| bb(b, x, y); let a = 9.min(g(1, 1).min(g(2, 0)) - 1);
    g(2, 1) == a && (g(3, 0) == a || g(3, 1) == a || g(0, 2) == a || g(1, 2) == a || g(2, 2) == a || g(3, 2) == a
        || (g(3, 1) == a - 1 && (g(3, 0) == a - 1 || g(3, 2) == a - 1)) || (g(3, 0) == a - 1 && g(3, 1) == a - 2 && g(3, 2) == a - 2)
        || (g(2, 2) == a - 1 && (g(1, 2) == a - 1 || g(2, 3) == a - 1 || g(3, 2) == a - 1))) }
fn reg10(b: u64) -> bool {
    let g = |x, y| bb(b, x, y);
    if g(0, 0) == 0 || g(1, 0) == 0 { return false; }
    if g(0, 0) == g(1, 0) || g(1, 0) == g(2, 0) || g(0, 1) == g(1, 1) || g(1, 1) == g(2, 1) { return false; }
    if g(0, 0) == g(0, 1) || g(1, 0) == g(1, 1) || g(2, 0) == g(2, 1) || g(2, 0) <= g(3, 0) { return false; }
    let a = g(0, 1).min(g(1, 1).min(g(2, 1))); if a > 10 { return false; }
    if g(3, 0) > a - 1 || g(3, 1) > a - 2 || g(0, 2) > a - 1 || g(1, 2) > a - 2 || g(2, 2) > a - 3 || g(3, 2) > a - 3 { return false; }
    for x in 0..4 { if g(x, 3) > a - 3 { return false; } }
    true }
fn goal10(b: u64) -> bool {
    let g = |x, y| bb(b, x, y); let a = g(0, 1).min(g(1, 1).min(g(2, 1)));
    (g(0, 2) == a - 1 && g(1, 2) == a - 2 && ((g(2, 2) == a - 3 && (g(2, 3) == a - 3 || g(3, 2) == a - 3))
        || (g(1, 3) == a - 3 && (g(0, 3) == a - 3 || g(2, 3) == a - 3))))
    || (g(3, 0) == a - 1 && g(3, 1) == a - 2 && g(3, 2) == a - 3 && (g(2, 2) == a - 3 || g(3, 3) == a - 3)) }
fn index(b: u64, r: &[u64; 16]) -> u64 { let mut v = 0; for i in 0..16 { if r[i] > 1 { v = v * r[i] + e(b, i) as u64; } } v }
/// the 8 symmetries: cell (x, y) of the image takes cell f(x, y) of b
fn sym(b: u64, s: usize) -> u64 { let mut o = 0; for y in 0..4 { for x in 0..4 {
    let (mut u, mut w) = (x, y); if s & 4 != 0 { std::mem::swap(&mut u, &mut w); } if s & 1 != 0 { u = 3 - u; } if s & 2 != 0 { w = 3 - w; }
    o |= ((b >> (4 * (u + 4 * w))) & 15) << (4 * (x + 4 * y)); } } o }
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let r = e(b, i); if r == 0 { 0 } else { 1u64 << r } }).sum() }

fn scan(path: &str, kind: u32) {
    let t = Tab::open(path); let _ = kind; println!("(every 16th used chunk)");
    let mut ph = vec![0u64; 16001]; let mut mv = [0u64; 4]; let (mut inval, mut tot) = (0u64, 0u64); let mut h16 = std::collections::HashMap::<u16, u64>::new();
    for &x in t.data.chunks(512).step_by(16).flatten() { tot += 1; let p = (x >> 2) as usize; if p > 16000 { inval += 1; continue; } ph[p] += 1; mv[(x & 3) as usize] += 1; *h16.entry(x).or_insert(0) += 1; }
    let val = tot - inval; let ent: f64 = h16.values().map(|&c| { let q = c as f64 / val as f64; -q * q.log2() }).sum();
    let mut zero = ph[0]; let one = ph[16000]; let _ = &mut zero;
    let mut acc = 0u64; let mut qs = vec![]; for (p, &c) in ph.iter().enumerate() { acc += c; for q in [0.1, 0.25, 0.5, 0.75, 0.9] { if qs.len() < 5 && acc as f64 >= q * val as f64 && qs.len() == [0.1, 0.25, 0.5, 0.75, 0.9].iter().position(|&z| z == q).unwrap() { qs.push(p as f64 / 16000.0); } } }
    println!("{path}: slots in used chunks {tot}, valid {val} ({:.1}%), prob 0: {:.1}%, prob 1: {:.1}%, quantiles 10/25/50/75/90%: {:?}",
        100.0 * val as f64 / tot as f64, 100.0 * zero as f64 / val as f64, 100.0 * one as f64 / val as f64, qs);
    println!("  moves {:?}; distinct 16-bit values {}, order-0 entropy {:.2} bits per valid entry (stored 16, plus {:.2} bits per slot for the invalid fill)",
        mv, h16.len(), ent, 16.0 * inval as f64 / tot as f64);
}

fn games(path: &str) -> Vec<Vec<u64>> { let w = read_any(path); let mut g = vec![]; let mut cur = vec![];
    for x in w { if x == 0 { if !cur.is_empty() { g.push(std::mem::take(&mut cur)); } } else { cur.push(x); } } if !cur.is_empty() { g.push(cur); } g }
/// boards to move: drop a word whose successor is the same board plus one tile (an afterstate of --tracex)
fn spawn(x: u64, y: u64) -> bool { let d = x ^ y; if d == 0 { return false; } let c = d.trailing_zeros() / 4;
    d & !(0xFu64 << (4 * c)) == 0 && (x >> (4 * c)) & 15 == 0 && matches!((y >> (4 * c)) & 15, 1 | 2) }
fn to_move(g: &[u64]) -> Vec<u64> { (0..g.len()).filter(|&i| !(i + 1 < g.len() && spawn(g[i], g[i + 1]))).map(|i| g[i]).collect() }

fn trace(f11: &str, f10: &str, lo: u64, hi: u64, files: &[String]) {
    let (t11, t10) = (Tab::open(f11), Tab::open(f10));
    for f in files {
        let gs = games(f); let (mut n, mut r11, mut e11, mut p11, mut r10, mut e10, mut used, mut sp) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0.0f64);
        let (mut dg, mut dn, mut dused, mut wins, mut band_games) = (0u64, 0u64, 0u64, 0u64, 0u64); let mut phist = [0u64; 11];
        for g in &gs {
            let won = g.iter().any(|&b| (0..16).any(|i| e(b, i) == 15)); if won { wins += 1; }
            let bs = to_move(g); let last = *g.last().unwrap(); let died_here = !won && tsum(last) >= lo && tsum(last) < hi;
            let mut inb = false; if died_here { dg += 1; }
            for &b in &bs { let s = tsum(b); if s < lo || s >= hi { continue; } inb = true; n += 1; if died_here { dn += 1; }
                let (mut best11, mut h11, mut hh11, mut best10, mut h10, mut hh10) = (-1.0f64, false, false, -1.0f64, false, false);
                for k in 0..8 { let x = sym(b, k);
                    if reg11(x) && !goal11(x) { h11 = true; if let Some(v) = t11.get(index(x, &R11)) { if (v >> 2) <= 16000 { hh11 = true; best11 = best11.max((v >> 2) as f64 / 16000.0); } } }
                    if reg10(x) && !goal10(x) { h10 = true; if let Some(v) = t10.get(index(x, &R10)) { if (v >> 2) <= 16000 { hh10 = true; best10 = best10.max((v >> 2) as f64 / 16000.0); } } } }
                if h11 { r11 += 1; } if hh11 { e11 += 1; phist[(best11 * 10.0) as usize] += 1; }
                if h10 { r10 += 1; } if hh10 { e10 += 1; }
                let u = (hh11 && best11 > 0.1) || (hh10 && best10 > 0.0); if u { used += 1; if died_here { dused += 1; } }
                if hh11 && best11 > 0.1 { p11 += 1; sp += best11; } }
            if inb { band_games += 1; } }
        let pc = |a: u64, b: u64| if b == 0 { 0.0 } else { 100.0 * a as f64 / b as f64 };
        println!("{f}: {} games, won {:.2}%, {band_games} enter [{lo},{hi}), {dg} die there ({:.2}% of all games)", gs.len(), pc(wins, gs.len() as u64), pc(dg, gs.len() as u64));
        println!("  {n} boards to move in the band: Tuple11 regular {:.1}%, entry {:.1}%, prob > 0.1 {:.1}% (mean prob {:.3}); Tuple10 regular {:.1}%, entry {:.1}%; move from a table {:.1}%",
            pc(r11, n), pc(e11, n), pc(p11, n), if p11 > 0 { sp / p11 as f64 } else { 0.0 }, pc(r10, n), pc(e10, n), pc(used, n));
        println!("  Tuple11 prob deciles of the boards with an entry: {:?}; boards of games that die in the band {dn}, move from a table {:.1}%", phist, pc(dused, dn));
    }
}

// a 64 KB table of the largest rank in a row of 4 nibbles: the far-row test as 4 loads, every orientation from the same table
fn rowmax() -> Vec<u8> { (0..65536u32).map(|r| (0..4).map(|k| (r >> (4 * k)) & 15).max().unwrap() as u8).collect() }
#[inline] fn far_excess_a(x: u64, k: u64) -> u64 { // A's search.rs form, copied for timing
    let e = |i: usize| (x >> (4 * i)) & 15; let mut mi = 0; for i in 1..16 { if e(i) > e(mi) { mi = i; } }
    let (r0, c0) = (mi / 4, mi % 4); if !((r0 == 0 || r0 == 3) && (c0 == 0 || c0 == 3)) { return 0; }
    let rn = if c0 == 0 { mi + 1 } else { mi - 1 }; let cn = if r0 == 0 { mi + 4 } else { mi - 4 };
    let far = if e(rn) >= e(cn) { (0..4).map(|c| e((3 - r0) * 4 + c)).max().unwrap() } else { (0..4).map(|r| e(r * 4 + (3 - c0))).max().unwrap() };
    far.saturating_sub(k) }
#[inline] fn lv_a(x: u64, k: u64, lo: u64, hi: u64) -> u64 { let s = tsum(x); if s >= lo && s < hi { far_excess_a(x, k) } else { 0 } }
/// the same value as far_excess_a with no tile sum: rows from the table, columns as nibble maxima of the four rows
#[inline] fn far_excess_t(x: u64, k: u64, rm: &[u8]) -> u64 {
    // largest tile and its cell: SWAR is not needed, the 4 row maxima from the table give the row, one scan of 4 nibbles the cell
    let row = |r: u64| ((x >> (16 * r)) & 0xFFFF) as usize; let m = [rm[row(0)], rm[row(1)], rm[row(2)], rm[row(3)]];
    let mut r0 = 0; for r in 1..4 { if m[r] > m[r0] { r0 = r; } } let rv = row(r0 as u64); let mut c0 = 0; for c in 1..4 { if (rv >> (4 * c)) & 15 > (rv >> (4 * c0)) & 15 { c0 = c; } }
    if !((r0 == 0 || r0 == 3) && (c0 == 0 || c0 == 3)) { return 0; }
    let mi = 4 * r0 + c0; let e = |i: usize| (x >> (4 * i)) & 15;
    let rn = if c0 == 0 { mi + 1 } else { mi - 1 }; let cn = if r0 == 0 { mi + 4 } else { mi - 4 };
    let far = if e(rn) >= e(cn) { m[3 - r0] as u64 } else { let c = 3 - c0; (0..4).map(|r| e(4 * r + c)).max().unwrap() };
    far.saturating_sub(k) }

fn bench(f: &str, lo: u64, hi: u64) {
    let gs = games(f); let mut bs: Vec<u64> = gs.iter().flat_map(|g| to_move(g)).filter(|&b| { let s = tsum(b); s >= lo && s < hi }).collect();
    bs.truncate(2_000_000); let rm = rowmax(); let n = bs.len() as f64; println!("{f}: {} band boards", bs.len());
    // correctness: the table form gives A's value on every board (same first-max tie rule? check, report mismatches)
    let mis = bs.iter().filter(|&&b| far_excess_t(b, 3, &rm) != far_excess_a(b, 3)).count(); println!("  table form against A's form: {mis} mismatches");
    let t = |name: &str, fun: &dyn Fn(u64) -> u64| { let mut best = f64::MAX; let mut acc = 0u64;
        for _ in 0..5 { let s = std::time::Instant::now(); for &b in &bs { acc = acc.wrapping_add(fun(std::hint::black_box(b))); } best = best.min(s.elapsed().as_nanos() as f64 / n); }
        println!("  {name:<44} {best:6.2} ns per board (check {acc})"); };
    t("tile sum alone (16 shifts)", &|b| tsum(b));
    t("A: tile sum gate + far_excess", &|b| lv_a(b, 3, lo, hi));
    t("A: far_excess alone (gate at the root)", &|b| far_excess_a(b, 3));
    t("row-max table far_excess (gate at the root)", &|b| far_excess_t(b, 3, &rm));
    t("macroxue Tuple11 regular, 8 symmetries", &|b| (0..8).filter(|&k| reg11(sym(b, k))).count() as u64);
    t("macroxue Tuple11 regular, identity only", &|b| reg11(b) as u64);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "scan" => scan(&a[2], a[3].parse().unwrap()),
        "trace" => trace(&a[2], &a[3], a[4].parse().unwrap(), a[5].parse().unwrap(), &a[6..]),
        "bench" => bench(&a[2], a[3].parse().unwrap(), a[4].parse().unwrap()),
        _ => panic!("scan | trace | bench"),
    }
}
