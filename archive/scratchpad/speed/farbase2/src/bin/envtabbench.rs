//! envtabbench: the lookup pattern of the envelope solve (envit) on a real envelope, binary search against envtab.
//!   envtabbench FILE [LAYERS=20] [STRIDE_1T=8] [STRIDE_4T=2] [PREFIX_BITS_LIST=28,32,36,40,44] [PREFIX_BITS=36] [FILTER_BITS=12] [lean|stats]
//! lean: without the variants that lost (rows, filter). stats: only the sizes of the layers and their bits per board.
//! HUGE=1: huge pages also on the arrays of the layers (boards, values).
//! FILE: per layer u32 index, u32 count, then count x (u64 board, f32 mass). Only the LAYERS largest layers and their
//! two successor layers are loaded. A run visits one chunk of 4096 boards out of STRIDE. For each visited board, each
//! move, each empty cell of the afterstate: one lookup of the successor with a 2 in layer i+1 and one of the successor
//! with a 4 in layer i+2, as in envit. Variants: gen (no lookup), bsearch, find, batch (find_batch per board),
//! solve_bs and solve_tab (the full value computation of envit with made-up layer values, old and patched form).
use g2048::{board::Tables, envtab::{EnvDir, EnvFilter, EnvRows, EnvTab, ABSENT}};
use rayon::prelude::*;
use std::io::{Read, Seek, SeekFrom};
use std::time::Instant;

// With HUGE=1 every allocation of 4 MiB or more (the boards and the values of a layer) is aligned to 2 MiB and marked
// MADV_HUGEPAGE, to see what huge pages on the arrays of the solver would give. The tables ask for it by themselves.
struct HugeAlloc;
static HUGE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
extern "C" { fn madvise(addr: *mut core::ffi::c_void, len: usize, advice: i32) -> i32; }
unsafe impl std::alloc::GlobalAlloc for HugeAlloc {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 {
        if l.size() >= (4 << 20) && HUGE.load(std::sync::atomic::Ordering::Relaxed) {
            let p = std::alloc::System.alloc(std::alloc::Layout::from_size_align_unchecked(l.size(), 2 << 20));
            if !p.is_null() { madvise(p as *mut _, l.size(), 14); }
            p
        } else { std::alloc::System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) { std::alloc::System.dealloc(p, l) }
}
#[global_allocator]
static GA: HugeAlloc = HugeAlloc;

fn max_exp(b: u64) -> u64 { (0..16).map(|i| (b >> (4 * i)) & 15).max().unwrap() }
fn cpu_s() -> f64 { let s = std::fs::read_to_string("/proc/self/stat").unwrap(); let r = &s[s.rfind(')').unwrap() + 2..];
    let f: Vec<&str> = r.split_whitespace().collect(); (f[11].parse::<f64>().unwrap() + f[12].parse::<f64>().unwrap()) / 100.0 }
fn rss_mb() -> u64 { let s = std::fs::read_to_string("/proc/self/status").unwrap();
    s.lines().find(|l| l.starts_with("VmHWM:")).map(|l| l.split_whitespace().nth(1).unwrap().parse::<u64>().unwrap() / 1024).unwrap_or(0) }

type Acc = (u64, u64, u64, u64); // boards, lookups, found, checksum
struct Ctx<'a> { t: &'a Tables, l1: &'a [u64], l2: &'a [u64], t1: &'a EnvTab, t2: &'a EnvTab, v1: &'a [f32], v2: &'a [f32], d1: &'a EnvDir, d2: &'a EnvDir, w1: &'a EnvRows, w2: &'a EnvRows, f1: &'a EnvFilter, f2: &'a EnvFilter, l0: &'a [u64], d0: &'a EnvDir }

#[inline(always)] fn succ(t: &Tables, b: u64, mut f: impl FnMut(u64, u64)) {
    for d in 0..4 { let (af, _) = t.mv(b, d); if af == b { continue; } if max_exp(af) == 15 { continue; }
        for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } f(af | 1 << (4 * c), af | 2 << (4 * c)); } } }
#[inline(never)] fn v_gen(x: &Ctx, ch: &[u64], a: &mut Acc) { for &b in ch { a.0 += 1; succ(x.t, b, |k1, k2| { a.1 += 2; a.3 = a.3.wrapping_add(k1 ^ k2); }); } }
#[inline(never)] fn v_bs(x: &Ctx, ch: &[u64], a: &mut Acc) { for &b in ch { a.0 += 1; succ(x.t, b, |k1, k2| { a.1 += 2;
    if let Ok(k) = x.l1.binary_search(&k1) { a.2 += 1; a.3 += k as u64; } if let Ok(k) = x.l2.binary_search(&k2) { a.2 += 1; a.3 += k as u64; } }); } }
#[inline(never)] fn v_find(x: &Ctx, ch: &[u64], a: &mut Acc) { for &b in ch { a.0 += 1; succ(x.t, b, |k1, k2| { a.1 += 2;
    if let Some(k) = x.t1.find(k1) { a.2 += 1; a.3 += k as u64; } if let Some(k) = x.t2.find(k2) { a.2 += 1; a.3 += k as u64; } }); } }
#[inline(never)] fn v_batch(x: &Ctx, ch: &[u64], a: &mut Acc) {
    let (mut k1, mut k2, mut r1, mut r2) = ([0u64; 64], [0u64; 64], [0u32; 64], [0u32; 64]);
    for &b in ch { a.0 += 1; let mut n = 0; succ(x.t, b, |p, q| { k1[n] = p; k2[n] = q; n += 1; });
        x.t1.find_batch(&k1[..n], &mut r1[..n]); x.t2.find_batch(&k2[..n], &mut r2[..n]); a.1 += 2 * n as u64;
        for j in 0..n { if r1[j] != ABSENT { a.2 += 1; a.3 += r1[j] as u64; } if r2[j] != ABSENT { a.2 += 1; a.3 += r2[j] as u64; } } } }
// the solve of envit as it is today
#[inline(always)] fn look(l: &[u64], v: &[f32], b: u64) -> f32 { match l.binary_search(&b) { Ok(k) => v[k], Err(_) => 0.0 } }
#[inline(never)] fn v_solve_bs(x: &Ctx, ch: &[u64], a: &mut Acc) { let t = x.t; for &b in ch { a.0 += 1; let (mut best, mut bd) = (0f32, 4u8);
    for d in 0..4 { let (af, _) = t.mv(b, d); if af == b { continue; }
        let v = if max_exp(af) == 15 { 1.0 } else { let (mut s, mut ne) = (0f64, 0u32);
            for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } ne += 1;
                s += 0.9 * look(x.l1, x.v1, af | 1 << (4 * c)) as f64 + 0.1 * look(x.l2, x.v2, af | 2 << (4 * c)) as f64; }
            (s / ne as f64) as f32 };
        if v > best { best = v; bd = d as u8; } }
    a.3 = a.3.wrapping_add(best.to_bits() as u64 * 5 + bd as u64); } }
// the solve of envit with the table and one batch per board (the patch)
#[inline(never)] fn v_solve_tab(x: &Ctx, ch: &[u64], a: &mut Acc) { let t = x.t;
    let (mut k1, mut k2, mut r1, mut r2) = ([0u64; 64], [0u64; 64], [0u32; 64], [0u32; 64]);
    for &b in ch { a.0 += 1; let (mut n, mut ne, mut kind) = (0usize, [0usize; 4], [0u8; 4]);       // kind: 0 illegal, 1 makes the 32768, 2 lookups
        for d in 0..4 { let (af, _) = t.mv(b, d); if af == b { continue; } if max_exp(af) == 15 { kind[d] = 1; continue; } kind[d] = 2;
            for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } k1[n] = af | 1 << (4 * c); k2[n] = af | 2 << (4 * c); n += 1; ne[d] += 1; } }
        x.t1.find_batch(&k1[..n], &mut r1[..n]); x.t2.find_batch(&k2[..n], &mut r2[..n]);
        let (mut best, mut bd, mut j) = (0f32, 4u8, 0usize);
        for d in 0..4 { if kind[d] == 0 { continue; }
            let v = if kind[d] == 1 { 1.0 } else { let mut s = 0f64;
                for _ in 0..ne[d] { let p = if r1[j] == ABSENT { 0.0 } else { x.v1[r1[j] as usize] }; let q = if r2[j] == ABSENT { 0.0 } else { x.v2[r2[j] as usize] };
                    s += 0.9 * p as f64 + 0.1 * q as f64; j += 1; }
                (s / ne[d] as f64) as f32 };
            if v > best { best = v; bd = d as u8; } }
        a.3 = a.3.wrapping_add(best.to_bits() as u64 * 5 + bd as u64); } }
#[inline(never)] fn v_dir(x: &Ctx, ch: &[u64], a: &mut Acc) { for &b in ch { a.0 += 1; succ(x.t, b, |k1, k2| { a.1 += 2;
    if let Some(k) = x.d1.find(x.l1, k1) { a.2 += 1; a.3 += k as u64; } if let Some(k) = x.d2.find(x.l2, k2) { a.2 += 1; a.3 += k as u64; } }); } }
#[inline(never)] fn v_dirbatch(x: &Ctx, ch: &[u64], a: &mut Acc) {
    let (mut k1, mut k2, mut r1, mut r2) = ([0u64; 64], [0u64; 64], [0u32; 64], [0u32; 64]);
    for &b in ch { a.0 += 1; let mut n = 0; succ(x.t, b, |p, q| { k1[n] = p; k2[n] = q; n += 1; });
        x.d1.find_batch(x.l1, &k1[..n], &mut r1[..n]); x.d2.find_batch(x.l2, &k2[..n], &mut r2[..n]); a.1 += 2 * n as u64;
        for j in 0..n { if r1[j] != ABSENT { a.2 += 1; a.3 += r1[j] as u64; } if r2[j] != ABSENT { a.2 += 1; a.3 += r2[j] as u64; } } } }
// the solve of envit with the prefix directory, one lookup at a time
#[inline(always)] fn lookd(d: &EnvDir, l: &[u64], v: &[f32], b: u64) -> f32 { match d.find(l, b) { Some(k) => v[k as usize], None => 0.0 } }
#[inline(never)] fn v_solve_dir(x: &Ctx, ch: &[u64], a: &mut Acc) { let t = x.t; for &b in ch { a.0 += 1; let (mut best, mut bd) = (0f32, 4u8);
    for d in 0..4 { let (af, _) = t.mv(b, d); if af == b { continue; }
        let v = if max_exp(af) == 15 { 1.0 } else { let (mut s, mut ne) = (0f64, 0u32);
            for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } ne += 1;
                s += 0.9 * lookd(x.d1, x.l1, x.v1, af | 1 << (4 * c)) as f64 + 0.1 * lookd(x.d2, x.l2, x.v2, af | 2 << (4 * c)) as f64; }
            (s / ne as f64) as f32 };
        if v > best { best = v; bd = d as u8; } }
    a.3 = a.3.wrapping_add(best.to_bits() as u64 * 5 + bd as u64); } }

#[inline(never)] fn v_rows(x: &Ctx, ch: &[u64], a: &mut Acc) { for &b in ch { a.0 += 1; succ(x.t, b, |k1, k2| { a.1 += 2;
    if let Some(k) = x.w1.find(x.l1, k1) { a.2 += 1; a.3 += k as u64; } if let Some(k) = x.w2.find(x.l2, k2) { a.2 += 1; a.3 += k as u64; } }); } }
// the solve of envit with the row directory, one lookup at a time (the patch)
#[inline(always)] fn lookw(d: &EnvRows, l: &[u64], v: &[f32], b: u64) -> f32 { match d.find(l, b) { Some(k) => v[k as usize], None => 0.0 } }
#[inline(never)] fn v_solve_rows(x: &Ctx, ch: &[u64], a: &mut Acc) { let t = x.t; for &b in ch { a.0 += 1; let (mut best, mut bd) = (0f32, 4u8);
    for d in 0..4 { let (af, _) = t.mv(b, d); if af == b { continue; }
        let v = if max_exp(af) == 15 { 1.0 } else { let (mut s, mut ne) = (0f64, 0u32);
            for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } ne += 1;
                s += 0.9 * lookw(x.w1, x.l1, x.v1, af | 1 << (4 * c)) as f64 + 0.1 * lookw(x.w2, x.l2, x.v2, af | 2 << (4 * c)) as f64; }
            (s / ne as f64) as f32 };
        if v > best { best = v; bd = d as u8; } }
    a.3 = a.3.wrapping_add(best.to_bits() as u64 * 5 + bd as u64); } }
#[inline(always)] fn fd(f: &EnvFilter, d: &EnvDir, l: &[u64], b: u64) -> Option<u32> { if f.may_contain(b) { d.find(l, b) } else { None } }
#[inline(never)] fn v_fdir(x: &Ctx, ch: &[u64], a: &mut Acc) { for &b in ch { a.0 += 1; succ(x.t, b, |k1, k2| { a.1 += 2;
    if let Some(k) = fd(x.f1, x.d1, x.l1, k1) { a.2 += 1; a.3 += k as u64; } if let Some(k) = fd(x.f2, x.d2, x.l2, k2) { a.2 += 1; a.3 += k as u64; } }); } }
#[inline(never)] fn v_fonly(x: &Ctx, ch: &[u64], a: &mut Acc) { for &b in ch { a.0 += 1; succ(x.t, b, |k1, k2| { a.1 += 2; a.2 += x.f1.may_contain(k1) as u64 + x.f2.may_contain(k2) as u64; }); } }
#[inline(always)] fn lookf(f: &EnvFilter, d: &EnvDir, l: &[u64], v: &[f32], b: u64) -> f32 { match fd(f, d, l, b) { Some(k) => v[k as usize], None => 0.0 } }
#[inline(never)] fn v_solve_fdir(x: &Ctx, ch: &[u64], a: &mut Acc) { let t = x.t; for &b in ch { a.0 += 1; let (mut best, mut bd) = (0f32, 4u8);
    for d in 0..4 { let (af, _) = t.mv(b, d); if af == b { continue; }
        let v = if max_exp(af) == 15 { 1.0 } else { let (mut s, mut ne) = (0f64, 0u32);
            for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } ne += 1;
                s += 0.9 * lookf(x.f1, x.d1, x.l1, x.v1, af | 1 << (4 * c)) as f64 + 0.1 * lookf(x.f2, x.d2, x.l2, x.v2, af | 2 << (4 * c)) as f64; }
            (s / ne as f64) as f32 };
        if v > best { best = v; bd = d as u8; } }
    a.3 = a.3.wrapping_add(best.to_bits() as u64 * 5 + bd as u64); } }
// the solve of envit with the prefix directory and one batch per afterstate (the shape of `afval`)
#[inline(never)] fn v_solve_dirb(x: &Ctx, ch: &[u64], a: &mut Acc) { let t = x.t; for &b in ch { a.0 += 1; let (mut best, mut bd) = (0f32, 4u8);
    for d in 0..4 { let (af, _) = t.mv(b, d); if af == b { continue; }
        let v = if max_exp(af) == 15 { 1.0 } else { let (mut k1, mut k2, mut r1, mut r2, mut ne) = ([0u64; 16], [0u64; 16], [ABSENT; 16], [ABSENT; 16], 0usize);
            for c in 0..16 { if (af >> (4 * c)) & 15 != 0 { continue; } k1[ne] = af | 1 << (4 * c); k2[ne] = af | 2 << (4 * c); ne += 1; }
            x.d1.find_batch(x.l1, &k1[..ne], &mut r1[..ne]); x.d2.find_batch(x.l2, &k2[..ne], &mut r2[..ne]);
            let mut s = 0f64;
            for j in 0..ne { let p = if r1[j] == ABSENT { 0.0 } else { x.v1[r1[j] as usize] }; let q = if r2[j] == ABSENT { 0.0 } else { x.v2[r2[j] as usize] }; s += 0.9 * p as f64 + 0.1 * q as f64; }
            (s / ne as f64) as f32 };
        if v > best { best = v; bd = d as u8; } }
    a.3 = a.3.wrapping_add(best.to_bits() as u64 * 5 + bd as u64); } }
// the lookup of the forward pass: every board of the layer, in sorted order, in its own layer
#[inline(never)] fn v_self_bs(x: &Ctx, ch: &[u64], a: &mut Acc) { for &b in ch { a.0 += 1; a.1 += 1; if let Ok(k) = x.l0.binary_search(&b) { a.2 += 1; a.3 += k as u64; } } }
#[inline(never)] fn v_self_dir(x: &Ctx, ch: &[u64], a: &mut Acc) { for &b in ch { a.0 += 1; a.1 += 1; if let Some(k) = x.d0.find(x.l0, b) { a.2 += 1; a.3 += k as u64; } } }

fn run(pool: &rayon::ThreadPool, v: usize, x: &Ctx, b: &[u64], stride: usize) -> Acc {
    pool.install(|| b.par_chunks(4096).enumerate().filter(|(ci, _)| ci % stride == 0).map(|(_, ch)| { let mut a: Acc = (0, 0, 0, 0);
        match v { 0 => v_gen(x, ch, &mut a), 1 => v_bs(x, ch, &mut a), 2 => v_find(x, ch, &mut a), 3 => v_batch(x, ch, &mut a), 4 => v_solve_bs(x, ch, &mut a), 5 => v_solve_tab(x, ch, &mut a), 6 => v_dir(x, ch, &mut a), 7 => v_dirbatch(x, ch, &mut a), 8 => v_solve_dir(x, ch, &mut a), 9 => v_rows(x, ch, &mut a), 10 => v_solve_rows(x, ch, &mut a), 11 => v_fdir(x, ch, &mut a), 12 => v_fonly(x, ch, &mut a), 13 => v_solve_fdir(x, ch, &mut a), 14 => v_solve_dirb(x, ch, &mut a), 15 => v_self_bs(x, ch, &mut a), _ => v_self_dir(x, ch, &mut a) }
        a }).reduce(|| (0, 0, 0, 0), |p, q| (p.0 + q.0, p.1 + q.1, p.2 + q.2, p.3.wrapping_add(q.3))))
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let huge = std::env::var("HUGE").map_or(false, |v| v == "1"); HUGE.store(huge, std::sync::atomic::Ordering::Relaxed);
    println!("huge pages on the layer arrays (HUGE=1): {huge}");
    let nl: usize = a.get(2).map_or(20, |s| s.parse().unwrap());
    let strides = [a.get(3).map_or(8, |s| s.parse().unwrap()), a.get(4).map_or(2, |s| s.parse().unwrap())];
    let t = Tables::new();
    let mut f = std::fs::File::open(&a[1]).unwrap(); let size = f.metadata().unwrap().len();
    let (mut heads, mut pos) = (Vec::new(), 0u64);
    while pos + 8 <= size { f.seek(SeekFrom::Start(pos)).unwrap(); let mut h = [0u8; 8]; f.read_exact(&mut h).unwrap();
        let (i, c) = (u32::from_le_bytes(h[..4].try_into().unwrap()) as usize, u32::from_le_bytes(h[4..].try_into().unwrap()) as usize);
        heads.push((i, c, pos + 8)); pos += 8 + 12 * c as u64; }
    let total: usize = heads.iter().map(|h| h.1).sum();
    let mut order: Vec<usize> = (0..heads.len()).collect(); order.sort_by_key(|&k| std::cmp::Reverse(heads[k].1));
    let mut sel: Vec<usize> = order.iter().take(nl).map(|&k| heads[k].0).collect(); sel.sort();
    let nlay = heads.iter().map(|h| h.0).max().unwrap() + 3;
    let mut need = vec![false; nlay]; for &i in &sel { need[i] = true; need[i + 1] = true; need[i + 2] = true; }
    let mut lay: Vec<Vec<u64>> = vec![Vec::new(); nlay];
    let (mut dups, mut unsorted, mut badsum) = (0usize, 0usize, 0usize);
    for &(i, c, at) in &heads { if !need[i] || c == 0 { continue; }
        let mut buf = vec![0u8; 12 * c]; f.seek(SeekFrom::Start(at)).unwrap(); f.read_exact(&mut buf).unwrap();
        let mut b: Vec<u64> = buf.chunks_exact(12).map(|r| u64::from_le_bytes(r[..8].try_into().unwrap())).collect();
        if b.windows(2).any(|w| w[0] >= w[1]) { unsorted += 1; b.par_sort_unstable(); }
        let n0 = b.len(); b.dedup(); dups += n0 - b.len();
        if g2048::net::tile_sum(b[0]) != 32276 + 2 * i as u64 { badsum += 1; }
        lay[i] = b; }
    println!("file: {} layers, {} boards. Selected the {} largest layers: {} to {}, {} boards, sizes {} to {}.", heads.len(), total, sel.len(), sel[0], sel[sel.len() - 1],
        sel.iter().map(|&i| lay[i].len()).sum::<usize>(), sel.iter().map(|&i| lay[i].len()).min().unwrap(), sel.iter().map(|&i| lay[i].len()).max().unwrap());
    println!("loaded layers not sorted in the file: {unsorted} (sorted here). duplicate boards removed: {dups}. layers whose tile sum is not 32276 + 2 i: {badsum}");

    // part 3 on real layers: bits per board of the sorted boards
    let (mut vb, mut ef, mut hi32, mut nk) = (0u64, 0u64, 0u64, 0u64);
    let (mut vmin, mut vmax, mut emin, mut emax) = (f64::MAX, 0f64, f64::MAX, 0f64);
    for &i in &sel { let b = &lay[i]; let n = b.len() as u64;
        let mut bytes = 0u64; let mut prev = 0u64; let mut dh = 0u64;
        for (k, &x) in b.iter().enumerate() { let d = x - prev; bytes += ((64 - (d | 1).leading_zeros() as u64) + 6) / 7; if k == 0 || (x >> 32) != (prev >> 32) { dh += 1; } prev = x; }
        let u = (b[b.len() - 1] - b[0]) as u128 + 1; let l = 127 - (u / n as u128).max(1).leading_zeros() as u64;
        let e = n * l + n + ((b[b.len() - 1] - b[0]) >> l) + 1;
        let (pv, pe) = (bytes as f64 * 8.0 / n as f64, e as f64 / n as f64);
        vmin = vmin.min(pv); vmax = vmax.max(pv); emin = emin.min(pe); emax = emax.max(pe);
        vb += bytes * 8; ef += e; hi32 += dh; nk += n; }
    println!("bits per board on the selected layers: delta + variable-length bytes {:.2} (per layer {:.2} to {:.2}), Elias-Fano {:.2} (per layer {:.2} to {:.2}), raw 64",
        vb as f64 / nk as f64, vmin, vmax, ef as f64 / nk as f64, emin, emax);
    println!("distinct high 32 bits: {} for {} boards ({:.1} boards per prefix). 4 low bytes + 8 bytes per prefix: {:.2} bits per board", hi32, nk, nk as f64 / hi32 as f64, (nk * 32 + hi32 * 64) as f64 / nk as f64);

    if a.get(8).map_or(false, |s| s == "stats") { println!("peak RSS {} MB", rss_mb()); return; }
    let vals: Vec<Vec<f32>> = lay.iter().map(|b| (0..b.len() as u32).map(|k| (k.wrapping_mul(2654435761) >> 8) as f32 / 16777216.0).collect()).collect();
    let pools = [rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap(), rayon::ThreadPoolBuilder::new().num_threads(4).build().unwrap()];
    let nkeys: usize = (0..nlay).filter(|&i| need[i]).map(|i| lay[i].len()).sum();
    let mut tabs: Vec<EnvTab> = Vec::new();
    for (pi, pool) in pools.iter().enumerate() { tabs.clear(); let (t0, c0) = (Instant::now(), cpu_s());
        let tb: Vec<EnvTab> = pool.install(|| lay.iter().map(|b| EnvTab::build(b)).collect());
        let (w, c) = (t0.elapsed().as_secs_f64(), cpu_s() - c0);
        println!("build with {} thread(s): {} boards in {:.3} s wall, {:.1} ns per board wall, {:.1} ns per board CPU, {:.2} bytes per board", [1, 4][pi], nkeys, w, w * 1e9 / nkeys as f64, c * 1e9 / nkeys as f64,
            tb.iter().map(|x| x.bytes()).sum::<usize>() as f64 / nkeys as f64);
        tabs = tb; }

    // prefix directories for several prefix lengths
    let pbits: Vec<u32> = a.get(5).map_or(vec![28, 32, 36, 40, 44], |s| s.split(',').map(|x| x.parse().unwrap()).collect());
    let pbest: u32 = a.get(6).map_or(36, |s| s.parse().unwrap());
    let dirload: usize = std::env::var("DIRLOAD").ok().and_then(|v| v.parse().ok()).unwrap_or(60);
    println!("load of the prefix table of the directories (DIRLOAD): {dirload}%");
    let mut dirs: Vec<Vec<EnvDir>> = Vec::new();
    for &pb in pbits.iter().chain(std::iter::once(&pbest)) { let (t0, c0) = (Instant::now(), cpu_s());
        let d: Vec<EnvDir> = pools[1].install(|| lay.iter().map(|b| EnvDir::build_load(b, pb, dirload)).collect());
        let (w, c) = (t0.elapsed().as_secs_f64(), cpu_s() - c0); let np: usize = d.iter().map(|x| x.prefixes()).sum();
        println!("directory with {} prefix bits, 4 threads: {:.1} ns per board wall, {:.1} ns per board CPU, {:.2} boards per prefix, {:.2} bytes per board", pb, w * 1e9 / nkeys as f64, c * 1e9 / nkeys as f64,
            nkeys as f64 / np as f64, d.iter().map(|x| x.bytes()).sum::<usize>() as f64 / nkeys as f64);
        dirs.push(d); }
    let (t0, c0) = (Instant::now(), cpu_s());
    let rows: Vec<EnvRows> = lay.iter().map(|b| EnvRows::build(b)).collect();
    { let (w, c) = (t0.elapsed().as_secs_f64(), cpu_s() - c0); let np: usize = rows.iter().map(|x| x.prefixes()).sum(); let used = (0..nlay).filter(|&i| need[i]).count();
      println!("row directory, 1 thread: {:.1} ns per board wall, {:.1} ns per board CPU, {:.2} boards per pair of rows, {:.2} bytes per board ({} layers loaded, the others cost 256 KiB each)", w * 1e9 / nkeys as f64, c * 1e9 / nkeys as f64,
        nkeys as f64 / np as f64, (0..nlay).filter(|&i| need[i]).map(|i| rows[i].bytes()).sum::<usize>() as f64 / nkeys as f64, used); }
    let fbits: usize = a.get(7).map_or(12, |s| s.parse().unwrap());
    let (t0, c0) = (Instant::now(), cpu_s());
    let filt: Vec<EnvFilter> = pools[1].install(|| lay.par_iter().map(|b| EnvFilter::build(b, fbits)).collect());
    { let (w, c) = (t0.elapsed().as_secs_f64(), cpu_s() - c0);
      println!("filter with {} bits per board, 4 threads (one layer per thread): {:.1} ns per board wall, {:.1} ns per board CPU, {:.2} bytes per board", fbits, w * 1e9 / nkeys as f64, c * 1e9 / nkeys as f64,
        (0..nlay).filter(|&i| need[i]).map(|i| filt[i].bytes()).sum::<usize>() as f64 / nkeys as f64); }
    let mut vars: Vec<(String, usize, usize)> = vec![("gen".into(), 0, 0), ("bsearch".into(), 1, 0), ("find".into(), 2, 0), ("batch".into(), 3, 0)];
    for (k, &pb) in pbits.iter().enumerate() { vars.push((format!("dir{pb}"), 6, k)); }
    vars.push((format!("dirbatch{pbest}"), 7, pbits.len()));
    vars.push(("solve_bs".into(), 4, 0)); vars.push(("solve_tab".into(), 5, 0)); vars.push((format!("solve_dir{pbest}"), 8, pbits.len()));
    vars.insert(4, ("rows".into(), 9, 0)); vars.push(("solve_rows".into(), 10, 0));
    vars.insert(5, (format!("filter+dir{pbest}"), 11, pbits.len())); vars.insert(6, ("filter only".into(), 12, 0)); vars.push((format!("solve_fdir{pbest}"), 13, pbits.len()));
    vars.push((format!("solve_dirb{pbest}"), 14, pbits.len()));
    if a.get(8).map_or(false, |s| s == "self") { vars = vec![("self_bs".into(), 15, pbits.len()), (format!("self_dir{pbest}"), 16, pbits.len())]; }
    if a.get(8).map_or(false, |s| s == "lean") { vars.retain(|q| ![9, 10, 11, 12, 13].contains(&q.1)); }
    for (pi, pool) in pools.iter().enumerate() { let th = [1usize, 4][pi]; let stride = strides[pi];
        println!("\n{} thread(s), one chunk of 4096 boards out of {}:", th, stride);
        println!("variant          boards     lookups   per board   found   wall s    CPU s   wall ns/lookup   CPU ns/lookup   minus gen (CPU)   CPU ns/board   checksum");
        let mut res: Vec<(Acc, f64, f64)> = Vec::new();
        for (vi, (name, v, dk)) in vars.iter().enumerate() { let (t0, c0) = (Instant::now(), cpu_s()); let mut acc: Acc = (0, 0, 0, 0);
            for &i in &sel { let x = Ctx { t: &t, l1: &lay[i + 1], l2: &lay[i + 2], t1: &tabs[i + 1], t2: &tabs[i + 2], v1: &vals[i + 1], v2: &vals[i + 2], d1: &dirs[*dk][i + 1], d2: &dirs[*dk][i + 2], w1: &rows[i + 1], w2: &rows[i + 2], f1: &filt[i + 1], f2: &filt[i + 2], l0: &lay[i], d0: &dirs[*dk][i] };
                let r = run(pool, *v, &x, &lay[i], stride); acc = (acc.0 + r.0, acc.1 + r.1, acc.2 + r.2, acc.3.wrapping_add(r.3)); }
            res.push((acc, t0.elapsed().as_secs_f64(), cpu_s() - c0));
            let (ac, w, c) = res[vi]; let selfm = vars[0].1 == 15; let lk = if selfm { ac.1.max(1) as f64 } else { res[1.min(vi)].0 .1.max(1) as f64 }; let gen = if selfm { 0.0 } else { res[0].2 };
            let ok = if [1, 2, 3, 6, 7, 9, 11].contains(v) { if ac == res[1.min(vi)].0 { "same as bsearch" } else { "DIFFERENT from bsearch" } } else if [4, 5, 8, 10, 13, 14].contains(v) { let k = vars.iter().position(|q| q.1 == 4).unwrap(); if k >= vi || ac.3 == res[k].0 .3 { "same as solve_bs" } else { "DIFFERENT from solve_bs" } } else if *v == 16 { if ac == res[0].0 { "same as self_bs" } else { "DIFFERENT from self_bs" } } else { "" };
            println!("{:<14} {:9} {:11} {:9.2} {:8.4} {:8.2} {:8.2} {:14.1} {:15.1} {:17.1} {:14.1}   {:016x} {}", name, ac.0, ac.1, ac.1 as f64 / ac.0 as f64, ac.2 as f64 / ac.1.max(1) as f64,
                w, c, w * 1e9 / lk, c * 1e9 / lk, (c - gen) * 1e9 / lk, c * 1e9 / ac.0 as f64, ac.3, ok); }
    }
    let thp = std::fs::read_to_string("/proc/self/smaps_rollup").ok().and_then(|s| s.lines().find(|l| l.starts_with("AnonHugePages:")).map(|l| l.split_whitespace().nth(1).unwrap().parse::<u64>().unwrap() / 1024)).unwrap_or(0);
    println!("\npeak RSS {} MB, of which in huge pages at the end {} MB (tables: {} MB)", rss_mb(), thp, tabs.iter().map(|x| x.bytes()).sum::<usize>() >> 20);
}
