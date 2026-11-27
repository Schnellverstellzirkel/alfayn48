// aggbench: stand-alone measurements for the envelope build.
// Part 1 "agg": merge duplicate (u64 key, f32 mass) records. Part 2 "look": static lookups. Part 3 "bytes": set coding.
// Usage: aggbench agg <method> <n> <rand|clus> [param]
//        aggbench look <method> <setsize> <rand|clus> [param]
//        aggbench bytes <setsize> <rand|clus>
// Env HUGE=1 asks for transparent huge pages (madvise) on large buffers.
// Counters are read in process (perf_event_open, user mode only): cycles, instructions, cache-misses.
#![allow(clippy::all)]
use rayon::prelude::*;
use std::alloc::{alloc, dealloc, Layout};
use std::arch::x86_64::*;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::io::Read;
use std::os::fd::FromRawFd;
use std::time::Instant;

unsafe fn syscall5(nr: i64, a: i64, b: i64, c: i64, d: i64, e: i64) -> i64 {
    let ret: i64;
    std::arch::asm!("syscall", inlateout("rax") nr => ret, in("rdi") a, in("rsi") b, in("rdx") c,
        in("r10") d, in("r8") e, lateout("rcx") _, lateout("r11") _, options(nostack));
    ret
}

// With HUGE=1 every allocation of 4 MiB or more is aligned to 2 MiB and marked MADV_HUGEPAGE.
struct HugeAlloc;
static HUGE_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
unsafe impl std::alloc::GlobalAlloc for HugeAlloc {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if l.size() >= (4 << 20) && HUGE_ON.load(std::sync::atomic::Ordering::Relaxed) {
            let p = std::alloc::System.alloc(Layout::from_size_align_unchecked(l.size(), 2 << 20));
            if !p.is_null() {
                syscall5(28, p as i64, l.size() as i64, 14, 0, 0);
            }
            p
        } else {
            std::alloc::System.alloc(l)
        }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        std::alloc::System.dealloc(p, l)
    }
}
#[global_allocator]
static GA: HugeAlloc = HugeAlloc;

fn huge() -> bool {
    std::env::var("HUGE").map(|v| v == "1").unwrap_or(false)
}

// ---------- aligned buffer ----------
struct ABuf<T> {
    p: *mut T,
    n: usize,
    lay: Layout,
}
unsafe impl<T: Send> Send for ABuf<T> {}
unsafe impl<T: Sync> Sync for ABuf<T> {}
impl<T: Copy> ABuf<T> {
    fn new(n: usize, zero: bool) -> Self {
        let bytes = n * std::mem::size_of::<T>() + 64;
        let align = if bytes >= (4 << 20) { 2 << 20 } else { 64 };
        let lay = Layout::from_size_align(bytes, align).unwrap();
        let p = unsafe { alloc(lay) };
        assert!(!p.is_null());
        if align > 64 && huge() {
            unsafe { syscall5(28, p as i64, bytes as i64, 14, 0, 0) };
        }
        if zero {
            unsafe { std::ptr::write_bytes(p, 0, bytes) };
        }
        ABuf { p: p as *mut T, n, lay }
    }
    fn s(&self) -> &[T] {
        unsafe { std::slice::from_raw_parts(self.p, self.n) }
    }
    fn m(&mut self) -> &mut [T] {
        unsafe { std::slice::from_raw_parts_mut(self.p, self.n) }
    }
}
impl<T> Drop for ABuf<T> {
    fn drop(&mut self) {
        unsafe { dealloc(self.p as *mut u8, self.lay) }
    }
}

// ---------- counters ----------
struct Perf {
    f: Vec<std::fs::File>,
}
impl Perf {
    fn new() -> Perf {
        let mut f = Vec::new();
        for cfg in [0u64, 1, 3] {
            let mut attr = [0u64; 8];
            attr[0] = 64u64 << 32; // type 0 (hardware), size 64
            attr[1] = cfg;
            attr[5] = 2 | 32 | 64; // inherit, exclude_kernel, exclude_hv
            let fd = unsafe { syscall5(298, attr.as_ptr() as i64, 0, -1, -1, 0) };
            if fd >= 0 {
                f.push(unsafe { std::fs::File::from_raw_fd(fd as i32) });
            }
        }
        Perf { f }
    }
    fn read(&mut self) -> [u64; 3] {
        let mut out = [0u64; 3];
        for (i, f) in self.f.iter_mut().enumerate() {
            let mut b = [0u8; 8];
            if f.read_exact(&mut b).is_ok() {
                out[i] = u64::from_le_bytes(b);
            }
        }
        out
    }
}
fn status_kb(field: &str) -> u64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap();
    for l in s.lines() {
        if l.starts_with(field) {
            return l.split_whitespace().nth(1).unwrap().parse().unwrap();
        }
    }
    0
}
fn cpu_sec() -> (f64, f64) {
    let mut ru = [0i64; 24];
    unsafe { syscall5(98, 0, ru.as_mut_ptr() as i64, 0, 0, 0) };
    (ru[0] as f64 + ru[1] as f64 * 1e-6, ru[2] as f64 + ru[3] as f64 * 1e-6)
}
// Busy seconds (all tasks) of the CPUs this process may run on. Used to see if another job shared the core.
fn core_busy() -> f64 {
    let st = std::fs::read_to_string("/proc/self/status").unwrap();
    let mut cpus: Vec<usize> = Vec::new();
    for l in st.lines() {
        if l.starts_with("Cpus_allowed_list:") {
            for part in l.split_whitespace().nth(1).unwrap().split(',') {
                let mut it = part.split('-');
                let a: usize = it.next().unwrap().parse().unwrap();
                let b: usize = it.next().map(|x| x.parse().unwrap()).unwrap_or(a);
                for c in a..=b {
                    cpus.push(c);
                }
            }
        }
    }
    let ps = std::fs::read_to_string("/proc/stat").unwrap();
    let mut busy = 0f64;
    for l in ps.lines() {
        let f: Vec<&str> = l.split_whitespace().collect();
        if f.len() > 8 && f[0].starts_with("cpu") && f[0].len() > 3 {
            if let Ok(id) = f[0][3..].parse::<usize>() {
                if cpus.contains(&id) {
                    for j in [1, 2, 3, 6, 7] {
                        busy += f[j].parse::<f64>().unwrap() / 100.0;
                    }
                }
            }
        }
    }
    busy
}
struct Bench {
    perf: Perf,
    cpu0: (f64, f64),
    busy0: f64,
    t0: Instant,
    c0: [u64; 3],
    rss0: u64,
    tag: String,
}
impl Bench {
    fn start(&mut self) {
        let _ = std::fs::write("/proc/self/clear_refs", "5");
        self.rss0 = status_kb("VmRSS:");
        self.busy0 = core_busy();
        self.c0 = self.perf.read();
        self.cpu0 = cpu_sec();
        self.t0 = Instant::now();
    }
    fn stop(&mut self, name: &str, items: usize, threads: usize, note: &str) {
        let dt = self.t0.elapsed().as_secs_f64();
        let (u1, s1) = cpu_sec();
        let (usr, sys) = (u1 - self.cpu0.0, s1 - self.cpu0.1);
        let cpu = usr + sys;
        let _ = threads;
        let c = self.perf.read();
        let other = ((core_busy() - self.busy0 - cpu) / dt).max(0.0);
        let hwm = status_kb("VmHWM:");
        let mut thp = 0u64;
        if let Ok(sm) = std::fs::read_to_string("/proc/self/smaps_rollup") {
            for l in sm.lines() {
                if l.starts_with("AnonHugePages:") {
                    thp = l.split_whitespace().nth(1).unwrap().parse().unwrap_or(0) / 1024;
                }
            }
        }
        let rss_mb = status_kb("VmRSS:") / 1024;
        let it = items as f64;
        println!(
            "RESULT {} {:<14} items={} wall={:.2} cpu={:.2} Mps_thread={:.2} cpu_ns={:.2} sys_ns={:.2} cyc={:.1} ins={:.1} miss={:.3} extraB={:.2} other={:.2} thp={}/{}MB {}",
            self.tag,
            name,
            items,
            dt,
            cpu,
            it / cpu / 1e6,
            cpu * 1e9 / it,
            sys * 1e9 / it,
            (c[0] - self.c0[0]) as f64 / it,
            (c[1] - self.c0[1]) as f64 / it,
            (c[2] - self.c0[2]) as f64 / it,
            (hwm.saturating_sub(self.rss0)) as f64 * 1024.0 / it,
            other,
            thp,
            rss_mb,
            note
        );
    }
}

// ---------- hashing and data ----------
#[inline(always)]
fn mix(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58476d1ce4e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
// Bijective table hash: multiply, xorshift, multiply. The top bits are well mixed.
#[inline(always)]
fn hash(k: u64) -> u64 {
    let x = k.wrapping_mul(0x9E3779B97F4A7C15);
    (x ^ (x >> 32)).wrapping_mul(0xD6E8FEB86659FD93)
}
#[inline(always)]
fn fr(h: u64, n: usize) -> usize {
    ((h as u128 * n as u128) >> 64) as usize
}
#[inline(always)]
fn key_of(j: u64, cl: bool, npre: u64) -> u64 {
    let r = mix(j.wrapping_add(1));
    if !cl {
        return r;
    }
    let r2 = mix(r ^ 0x6A09_E667_F3BC_C909);
    let pre = mix((r2 >> 32) % npre + 77) & 0x00FF_FFFF;
    let lo = (r & r2) & 0x7777_7777;
    (0xCBu64 << 56) | (pre << 32) | lo
}

trait Keyed: Copy + Send + Sync {
    fn k(&self) -> u64;
}
trait Rec: Keyed {
    fn new(k: u64, v: f32) -> Self;
    fn v(&self) -> f32;
}
#[repr(C)]
#[derive(Clone, Copy)]
struct R16 {
    k: u64,
    v: f32,
    p: u32,
}
#[repr(C, packed)]
#[derive(Clone, Copy)]
struct R12 {
    k: u64,
    v: f32,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct P16 {
    k: u64,
    i: u32,
    p: u32,
}
impl Keyed for R16 {
    #[inline(always)]
    fn k(&self) -> u64 {
        self.k
    }
}
impl Rec for R16 {
    #[inline(always)]
    fn new(k: u64, v: f32) -> Self {
        R16 { k, v, p: 0 }
    }
    #[inline(always)]
    fn v(&self) -> f32 {
        self.v
    }
}
impl Keyed for R12 {
    #[inline(always)]
    fn k(&self) -> u64 {
        self.k
    }
}
impl Rec for R12 {
    #[inline(always)]
    fn new(k: u64, v: f32) -> Self {
        R12 { k, v }
    }
    #[inline(always)]
    fn v(&self) -> f32 {
        self.v
    }
}
impl Keyed for P16 {
    #[inline(always)]
    fn k(&self) -> u64 {
        self.k
    }
}

fn gen_stream<R: Rec>(n: usize, d: u64, cl: bool) -> ABuf<R> {
    let mut b: ABuf<R> = ABuf::new(n, false);
    let npre = (d / 4096).max(1);
    b.m().par_iter_mut().enumerate().for_each(|(i, o)| {
        let r = mix(i as u64 ^ 0xA5A5_5A5A_1234_5678);
        let j = fr(r, d as usize) as u64;
        *o = R::new(key_of(j, cl, npre), 1.0 + (r & 3) as f32);
    });
    b
}

#[derive(Default, Clone, Copy, Debug)]
struct Check {
    cnt: u64,
    ks: u64,
    ms: u64,
}
impl Check {
    #[inline(always)]
    fn add(&mut self, k: u64, v: f32) {
        self.cnt += 1;
        self.ks = self.ks.wrapping_add(k);
        self.ms += v as u64;
    }
    fn s(&self) -> String {
        format!("check={}:{:016x}:{}", self.cnt, self.ks, self.ms)
    }
}

// ---------- fast hasher for std HashMap ----------
#[derive(Default)]
struct Fx(u64);
impl Hasher for Fx {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _: &[u8]) {
        unreachable!()
    }
    #[inline(always)]
    fn write_u64(&mut self, k: u64) {
        self.0 = hash(k);
    }
}

// ---------- linear probing table, 12 bytes per slot, key 0 is empty ----------
struct Lp {
    b: ABuf<u8>,
    n: usize,
}
impl Lp {
    fn new(n: usize) -> Lp {
        Lp { b: ABuf::new(n * 12 + 16, true), n }
    }
    #[inline(always)]
    unsafe fn pf(&self, i: usize) {
        let p = self.b.p.add(i * 12);
        _mm_prefetch(p as *const i8, _MM_HINT_T0);
        _mm_prefetch(p.add(11) as *const i8, _MM_HINT_T0);
    }
    #[inline(always)]
    unsafe fn add_at(&self, mut i: usize, k: u64, v: f32) {
        let base = self.b.p;
        loop {
            let s = base.add(i * 12);
            let sk = (s as *const u64).read_unaligned();
            if sk == k {
                let vp = s.add(8) as *mut f32;
                vp.write_unaligned(vp.read_unaligned() + v);
                return;
            }
            if sk == 0 {
                (s as *mut u64).write_unaligned(k);
                (s.add(8) as *mut f32).write_unaligned(v);
                return;
            }
            i += 1;
            if i == self.n {
                i = 0;
            }
        }
    }
    #[inline(always)]
    unsafe fn get_at(&self, mut i: usize, k: u64) -> f32 {
        let base = self.b.p;
        loop {
            let s = base.add(i * 12);
            let sk = (s as *const u64).read_unaligned();
            if sk == k {
                return (s.add(8) as *const f32).read_unaligned();
            }
            if sk == 0 {
                return 0.0;
            }
            i += 1;
            if i == self.n {
                i = 0;
            }
        }
    }
    fn check(&self) -> Check {
        let mut c = Check::default();
        for i in 0..self.n {
            unsafe {
                let s = self.b.p.add(i * 12);
                let sk = (s as *const u64).read_unaligned();
                if sk != 0 {
                    c.add(sk, (s.add(8) as *const f32).read_unaligned());
                }
            }
        }
        c
    }
}

// ---------- sorting ----------
// LSD radix sort on the 64-bit key. All histograms in one pass. A pass whose digit is constant is skipped.
fn lsd_radix<R: Keyed>(a: &mut [R], tmp: &mut [R], bits: u32) -> u32 {
    let n = a.len();
    let passes = ((64 + bits - 1) / bits) as usize;
    let nb = 1usize << bits;
    let mask = (nb - 1) as u64;
    let mut hist = vec![0u32; passes * nb];
    for r in a.iter() {
        let k = r.k();
        for p in 0..passes {
            unsafe { *hist.get_unchecked_mut(p * nb + ((k >> (p as u32 * bits)) & mask) as usize) += 1 };
        }
    }
    let mut src = a.as_mut_ptr();
    let mut dst = tmp.as_mut_ptr();
    let mut done = 0u32;
    for p in 0..passes {
        let h = &mut hist[p * nb..(p + 1) * nb];
        if h.iter().any(|&c| c as usize == n) {
            continue;
        }
        let mut sum = 0u32;
        for c in h.iter_mut() {
            let t = *c;
            *c = sum;
            sum += t;
        }
        let sh = p as u32 * bits;
        unsafe {
            for i in 0..n {
                let r = *src.add(i);
                let d = ((r.k() >> sh) & mask) as usize;
                let o = *h.get_unchecked(d);
                *h.get_unchecked_mut(d) = o + 1;
                *dst.add(o as usize) = r;
            }
        }
        std::mem::swap(&mut src, &mut dst);
        done += 1;
    }
    if done & 1 == 1 {
        a.copy_from_slice(tmp);
    }
    done
}

// One scan that merges equal keys in place. Returns the number of distinct keys.
fn merge_scan<R: Rec>(a: &mut [R]) -> usize {
    let n = a.len();
    if n == 0 {
        return 0;
    }
    let mut w = 0usize;
    let mut ck = a[0].k();
    let mut cv = 0f32;
    unsafe {
        for i in 0..n {
            let r = *a.get_unchecked(i);
            let (k, v) = (r.k(), r.v());
            *a.get_unchecked_mut(w) = R::new(ck, cv);
            let same = k == ck;
            w += (!same) as usize;
            cv = if same { cv + v } else { v };
            ck = k;
        }
        *a.get_unchecked_mut(w) = R::new(ck, cv);
    }
    w + 1
}
fn check_recs<R: Rec>(a: &[R]) -> Check {
    let mut c = Check::default();
    for r in a {
        c.add(r.k(), r.v());
    }
    c
}

// ---------- partitioning ----------
fn hist_starts<R: Keyed, F: Fn(u64) -> usize>(src: &[R], nb: usize, f: &F) -> Vec<usize> {
    let mut h = vec![0usize; nb + 1];
    for r in src {
        h[f(r.k()) + 1] += 1;
    }
    for b in 0..nb {
        h[b + 1] += h[b];
    }
    h
}
fn scatter_plain<R: Keyed, F: Fn(u64) -> usize>(src: &[R], dst: *mut R, starts: &[usize], f: &F) {
    let mut pos: Vec<usize> = starts[..starts.len() - 1].to_vec();
    for r in src {
        let b = f(r.k());
        unsafe {
            let p = *pos.get_unchecked(b);
            *dst.add(p) = *r;
            *pos.get_unchecked_mut(b) = p + 1;
        }
    }
}
#[repr(C, align(64))]
#[derive(Clone, Copy)]
struct Line([R16; 4]);
// Software write-combining: one cache line of 4 records per bucket, flushed with a non-temporal 64-byte store.
// dst must be 64-byte aligned.
fn scatter_wc<F: Fn(u64) -> usize>(src: &[R16], dst: *mut R16, starts: &[usize], f: &F) {
    let nb = starts.len() - 1;
    let mut bufs = vec![Line([R16 { k: 0, v: 0.0, p: 0 }; 4]); nb];
    let mut pos: Vec<usize> = starts[..nb].to_vec();
    unsafe {
        for r in src {
            let b = f(r.k);
            let p = *pos.get_unchecked(b);
            let s = p & 3;
            let line = bufs.get_unchecked_mut(b);
            line.0[s] = *r;
            *pos.get_unchecked_mut(b) = p + 1;
            if s == 3 {
                let l0 = p - 3;
                if l0 >= *starts.get_unchecked(b) {
                    _mm512_stream_si512(dst.add(l0) as *mut _, _mm512_load_si512(line as *const Line as *const _));
                } else {
                    for q in starts[b]..=p {
                        *dst.add(q) = line.0[q & 3];
                    }
                }
            }
        }
        for b in 0..nb {
            let p = pos[b];
            let lo = (p & !3).max(starts[b]);
            for q in lo..p {
                *dst.add(q) = bufs[b].0[q & 3];
            }
        }
        _mm_sfence();
    }
}

// Aggregates one bucket in a small table that stays in L2. Emits and clears in one scan.
fn bucket_agg(recs: &[R16], tk: &mut Vec<u64>, tv: &mut Vec<f32>, skip: u32, chk: &mut Check) {
    if recs.is_empty() {
        return;
    }
    let cap = (recs.len() + recs.len() / 4 + 8).next_power_of_two();
    let cb = cap.trailing_zeros();
    if tk.len() < cap {
        tk.resize(cap, 0);
        tv.resize(cap, 0.0);
    }
    let mask = cap - 1;
    unsafe {
        for r in recs {
            let h = hash(r.k);
            let mut i = ((h << skip) >> (64 - cb)) as usize;
            loop {
                let sk = *tk.get_unchecked(i);
                if sk == r.k {
                    *tv.get_unchecked_mut(i) += r.v;
                    break;
                }
                if sk == 0 {
                    *tk.get_unchecked_mut(i) = r.k;
                    *tv.get_unchecked_mut(i) = r.v;
                    break;
                }
                i = (i + 1) & mask;
            }
        }
        for i in 0..cap {
            let k = *tk.get_unchecked(i);
            if k != 0 {
                chk.add(k, *tv.get_unchecked(i));
                *tk.get_unchecked_mut(i) = 0;
            }
        }
    }
}

fn run_agg(b: &mut Bench, method: &str, n: usize, cl: bool, param: usize) {
    let d = (n / 3) as u64;
    match method {
        "std" | "fx" | "fxcap" => {
            let recs: ABuf<R16> = gen_stream(n, d, cl);
            b.start();
            let mut c = Check::default();
            if method == "std" {
                let mut m: HashMap<u64, f32> = HashMap::new();
                for r in recs.s() {
                    *m.entry(r.k).or_insert(0.0) += r.v;
                }
                for (k, v) in m.iter() {
                    c.add(*k, *v);
                }
            } else {
                let mut m: HashMap<u64, f32, BuildHasherDefault<Fx>> = HashMap::default();
                if method == "fxcap" {
                    m.reserve(d as usize);
                }
                for r in recs.s() {
                    *m.entry(r.k).or_insert(0.0) += r.v;
                }
                for (k, v) in m.iter() {
                    c.add(*k, *v);
                }
            }
            b.stop(method, n, 1, &c.s());
        }
        "lp" | "lppf" => {
            let recs: ABuf<R16> = gen_stream(n, d, cl);
            let load = if param == 0 { 60 } else { param };
            let batch = std::env::var("PFB").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(16).min(64);
            b.start();
            let ns = (d as usize * 100) / load;
            let t = Lp::new(ns);
            unsafe {
                if method == "lp" {
                    for r in recs.s() {
                        t.add_at(fr(hash(r.k), ns), r.k, r.v);
                    }
                } else {
                    let mut idx = [0usize; 64];
                    for ch in recs.s().chunks(batch) {
                        for (j, r) in ch.iter().enumerate() {
                            idx[j] = fr(hash(r.k), ns);
                            t.pf(idx[j]);
                        }
                        for (j, r) in ch.iter().enumerate() {
                            t.add_at(idx[j], r.k, r.v);
                        }
                    }
                }
            }
            let c = t.check();
            b.stop(&format!("{}{}", method, load), n, 1, &format!("{} tableB/rec={:.2}", c.s(), ns as f64 * 12.0 / n as f64));
        }
        "sort" | "psort" | "lsd8" | "lsd11" => {
            let mut recs: ABuf<R16> = gen_stream(n, d, cl);
            b.start();
            let mut passes = 0;
            match method {
                "sort" => recs.m().sort_unstable_by_key(|r| r.k),
                "psort" => recs.m().par_sort_unstable_by_key(|r| r.k),
                _ => {
                    let mut tmp: ABuf<R16> = ABuf::new(n, false);
                    passes = lsd_radix(recs.m(), tmp.m(), if method == "lsd8" { 8 } else { 11 });
                }
            }
            let w = merge_scan(recs.m());
            let c = check_recs(&recs.s()[..w]);
            let th = if method == "psort" { rayon::current_num_threads() } else { 1 };
            b.stop(method, n, th, &format!("{} passes={} threads={}", c.s(), passes, th));
        }
        "lsd8r12" | "lsd11r12" => {
            let mut recs: ABuf<R12> = gen_stream(n, d, cl);
            b.start();
            let mut tmp: ABuf<R12> = ABuf::new(n, false);
            let passes = lsd_radix(recs.m(), tmp.m(), if method == "lsd8r12" { 8 } else { 11 });
            let w = merge_scan(recs.m());
            let c = check_recs(&recs.s()[..w]);
            b.stop(method, n, 1, &format!("{} passes={}", c.s(), passes));
        }
        // ph: partition by hash, plain scatter. phwc: with write-combining. pk/pkwc: partition by high key bits.
        // suffix s: per-bucket sort and merge scan. suffix r: per-bucket LSD radix. default: per-bucket hash table.
        "ph" | "phwc" | "pk" | "pkwc" | "pkwcs" | "pkwcr" | "phwcs" => {
            let recs: ABuf<R16> = gen_stream(n, d, cl);
            let bits = if param == 0 { 12 } else { param as u32 };
            let nb = 1usize << bits;
            b.start();
            let by_hash = method.starts_with("ph");
            let (mut mn, mut mx) = (u64::MAX, 0u64);
            if !by_hash {
                for r in recs.s() {
                    mn = mn.min(r.k);
                    mx = mx.max(r.k);
                }
            }
            let rb = 64 - (mx.wrapping_sub(mn)).leading_zeros();
            let sh = rb.saturating_sub(bits);
            let fh = |k: u64| (hash(k) >> (64 - bits)) as usize;
            let fk = |k: u64| ((k - mn) >> sh) as usize;
            let mut dst: ABuf<R16> = ABuf::new(n, false);
            let t1 = Instant::now();
            let starts = if by_hash { hist_starts(recs.s(), nb, &fh) } else { hist_starts(recs.s(), nb, &fk) };
            let th = t1.elapsed().as_secs_f64();
            let wc = method.contains("wc");
            match (by_hash, wc) {
                (true, false) => scatter_plain(recs.s(), dst.p, &starts, &fh),
                (true, true) => scatter_wc(recs.s(), dst.p, &starts, &fh),
                (false, false) => scatter_plain(recs.s(), dst.p, &starts, &fk),
                (false, true) => scatter_wc(recs.s(), dst.p, &starts, &fk),
            }
            let tp = t1.elapsed().as_secs_f64();
            let mut c = Check::default();
            let mut maxb = 0;
            if method.ends_with('s') || method.ends_with('r') {
                let radix = method.ends_with('r');
                let mut tmp: Vec<R16> = Vec::new();
                let dm = dst.m();
                for bk in 0..nb {
                    let s = &mut dm[starts[bk]..starts[bk + 1]];
                    maxb = maxb.max(s.len());
                    if s.is_empty() {
                        continue;
                    }
                    if radix {
                        if tmp.len() < s.len() {
                            tmp.resize(s.len(), R16 { k: 0, v: 0.0, p: 0 });
                        }
                        lsd_radix(s, &mut tmp[..s.len()], 8);
                    } else if by_hash {
                        s.sort_unstable_by_key(|r| hash(r.k));
                    } else {
                        s.sort_unstable_by_key(|r| r.k);
                    }
                    let w = merge_scan(s);
                    for r in &s[..w] {
                        c.add(r.k, r.v);
                    }
                }
            } else {
                let (mut tk, mut tv) = (Vec::new(), Vec::new());
                let skip = if by_hash { bits } else { 0 };
                for bk in 0..nb {
                    let s = &dst.s()[starts[bk]..starts[bk + 1]];
                    maxb = maxb.max(s.len());
                    bucket_agg(s, &mut tk, &mut tv, skip, &mut c);
                }
            }
            let tt = t1.elapsed().as_secs_f64();
            b.stop(
                &format!("{}{}", method, bits),
                n,
                1,
                &format!("{} hist_ns={:.2} scatter_ns={:.2} bucket_ns={:.2} maxbucket={}", c.s(), th * 1e9 / n as f64, (tp - th) * 1e9 / n as f64, (tt - tp) * 1e9 / n as f64, maxb),
            );
        }
        // st12: the stream goes straight into one 64-byte line per bucket (5 records of 12 bytes, fill count in the
        // last 4 bytes). A full line is written with one non-temporal store into the bucket's block storage, which is
        // allocated and touched before the timer starts (a real program reuses it). No histogram pass.
        "st12" => {
            let recs: ABuf<R16> = gen_stream(n, d, cl);
            let bits = if param == 0 { 12 } else { param as u32 };
            let nb = 1usize << bits;
            let capb = (n / nb / 5) * 11 / 10 + 64;
            let mut store: ABuf<[u8; 64]> = ABuf::new(nb * capb, false);
            for i in (0..nb * capb).step_by(32) {
                store.m()[i][0] = 0;
            }
            let mut bufs: ABuf<[u8; 64]> = ABuf::new(nb, true);
            let _ = bufs.m();
            let mut nblk = vec![0u32; nb];
            b.start();
            let t1 = Instant::now();
            unsafe {
                for r in recs.s() {
                    let bk = (hash(r.k) >> (64 - bits)) as usize;
                    let line = bufs.p.add(bk) as *mut u8;
                    let c = (line.add(60) as *const u32).read() as usize;
                    (line.add(c * 12) as *mut u64).write_unaligned(r.k);
                    (line.add(c * 12 + 8) as *mut f32).write_unaligned(r.v);
                    if c == 4 {
                        let q = *nblk.get_unchecked(bk) as usize;
                        assert!(q < capb);
                        _mm512_stream_si512(store.p.add(bk * capb + q) as *mut _, _mm512_load_si512(line as *const _));
                        *nblk.get_unchecked_mut(bk) = q as u32 + 1;
                        (line.add(60) as *mut u32).write(0);
                    } else {
                        (line.add(60) as *mut u32).write(c as u32 + 1);
                    }
                }
                _mm_sfence();
            }
            let tp = t1.elapsed().as_secs_f64();
            let mut c = Check::default();
            let (mut tk, mut tv): (Vec<u64>, Vec<f32>) = (Vec::new(), Vec::new());
            unsafe {
                for bk in 0..nb {
                    let tail = bufs.p.add(bk) as *const u8;
                    let nt = (tail.add(60) as *const u32).read() as usize;
                    let len = nblk[bk] as usize * 5 + nt;
                    if len == 0 {
                        continue;
                    }
                    let cap = (len + len / 4 + 8).next_power_of_two();
                    let cb = cap.trailing_zeros();
                    if tk.len() < cap {
                        tk.resize(cap, 0);
                        tv.resize(cap, 0.0);
                    }
                    let mask = cap - 1;
                    let base = store.p.add(bk * capb) as *const u8;
                    for j in 0..len {
                        let p = if j < len - nt { base.add((j / 5) * 64 + (j % 5) * 12) } else { tail.add((j - (len - nt)) * 12) };
                        let k = (p as *const u64).read_unaligned();
                        let v = (p.add(8) as *const f32).read_unaligned();
                        let mut i = ((hash(k) << bits) >> (64 - cb)) as usize;
                        loop {
                            let sk = *tk.get_unchecked(i);
                            if sk == k {
                                *tv.get_unchecked_mut(i) += v;
                                break;
                            }
                            if sk == 0 {
                                *tk.get_unchecked_mut(i) = k;
                                *tv.get_unchecked_mut(i) = v;
                                break;
                            }
                            i = (i + 1) & mask;
                        }
                    }
                    for i in 0..cap {
                        let k = *tk.get_unchecked(i);
                        if k != 0 {
                            c.add(k, *tv.get_unchecked(i));
                            *tk.get_unchecked_mut(i) = 0;
                        }
                    }
                }
            }
            let tt = t1.elapsed().as_secs_f64();
            b.stop(
                &format!("st12_{}", bits),
                n,
                1,
                &format!("{} scatter_ns={:.2} bucket_ns={:.2} storeB/rec={:.2}", c.s(), tp * 1e9 / n as f64, (tt - tp) * 1e9 / n as f64, (nb * capb * 64) as f64 / n as f64),
            );
        }
        _ => panic!("unknown agg method"),
    }
}

// ---------- lookups ----------
#[inline(always)]
fn valf(k: u64) -> f32 {
    (mix(k) >> 40) as f32 + 1.0
}
#[inline(always)]
fn lower_bound(a: &[u64], x: u64) -> usize {
    let mut base = 0usize;
    let mut len = a.len();
    if len == 0 {
        return 0;
    }
    unsafe {
        while len > 1 {
            let half = len / 2;
            base += if *a.get_unchecked(base + half - 1) < x { half } else { 0 };
            len -= half;
        }
        base + (*a.get_unchecked(base) < x) as usize
    }
}
fn eyt_build(sk: &[u64], sv: &[f32], ek: &mut [u64], ev: &mut [f32], i: &mut usize, k: usize) {
    if k < ek.len() {
        eyt_build(sk, sv, ek, ev, i, 2 * k);
        ek[k] = sk[*i];
        ev[k] = sv[*i];
        *i += 1;
        eyt_build(sk, sv, ek, ev, i, 2 * k + 1);
    }
}


fn run_look(b: &mut Bench, method: &str, s: usize, cl: bool, param: usize) {
    let npre = ((s as u64) / 4096).max(1);
    let np: usize = std::env::var("NP").ok().and_then(|v| v.parse::<f64>().ok()).map(|v| v as usize).unwrap_or(40_000_000);
    let mut keys: Vec<u64> = (0..s as u64).into_par_iter().map(|j| key_of(j, cl, npre)).collect();
    keys.par_sort_unstable();
    keys.dedup();
    let n = keys.len();
    let vals: Vec<f32> = keys.par_iter().map(|&k| valf(k)).collect();
    let probes: Vec<u64> = (0..np as u64)
        .into_par_iter()
        .map(|i| {
            let r = mix(i ^ 0x0F0F_1234_9999_0001);
            let j = fr(mix(r), s) as u64;
            if r % 5 < 4 {
                key_of(j, cl, npre)
            } else {
                key_of(s as u64 + j, cl, npre)
            }
        })
        .collect();
    let mut out: Vec<f32> = vec![0.0; np];
    let mut bpk = 12.0f64;
    let mut note = String::new();
    match method {
        "bs" | "bsl" => {
            b.start();
            if method == "bs" {
                for (o, &x) in out.iter_mut().zip(probes.iter()) {
                    *o = match keys.binary_search(&x) {
                        Ok(p) => vals[p],
                        Err(_) => 0.0,
                    };
                }
            } else {
                for (o, &x) in out.iter_mut().zip(probes.iter()) {
                    let p = lower_bound(&keys, x);
                    *o = if p < n && keys[p] == x { vals[p] } else { 0.0 };
                }
            }
        }
        "eyt" => {
            let mut ek = vec![0u64; n + 1];
            let mut ev = vec![0f32; n + 1];
            let mut i = 0;
            eyt_build(&keys, &vals, &mut ek, &mut ev, &mut i, 1);
            b.start();
            let ep = ek.as_ptr();
            for (o, &x) in out.iter_mut().zip(probes.iter()) {
                let mut k = 1usize;
                unsafe {
                    while k <= n {
                        _mm_prefetch(ep.wrapping_add(k * 16) as *const i8, _MM_HINT_T0);
                        k = 2 * k + (*ep.add(k) < x) as usize;
                    }
                    k >>= k.trailing_ones() + 1;
                    *o = if k != 0 && *ep.add(k) == x { *ev.get_unchecked(k) } else { 0.0 };
                }
            }
        }
        "rix" | "rixpf" => {
            let rbits = if param == 0 { 20 } else { param as u32 };
            let (mn, mx) = (keys[0], keys[n - 1]);
            let rb = 64 - (mx - mn).leading_zeros();
            let sh = rb.saturating_sub(rbits);
            let nb = 1usize << rbits;
            let mut idx = vec![0u32; nb + 2];
            for &k in &keys {
                idx[((k - mn) >> sh) as usize + 1] += 1;
            }
            for t in 0..nb {
                idx[t + 1] += idx[t];
            }
            idx[nb + 1] = idx[nb];
            bpk = 12.0 + (nb as f64 * 4.0) / n as f64;
            b.start();
            let one = |x: u64, idx: &[u32]| -> f32 {
                if x < mn || x > mx {
                    return 0.0;
                }
                let t = ((x - mn) >> sh) as usize;
                let (lo, hi) = (idx[t] as usize, idx[t + 1] as usize);
                let p = lo + lower_bound(&keys[lo..hi], x);
                if p < hi && keys[p] == x {
                    vals[p]
                } else {
                    0.0
                }
            };
            if method == "rix" {
                for (o, &x) in out.iter_mut().zip(probes.iter()) {
                    *o = one(x, &idx);
                }
            } else {
                for (oc, pc) in out.chunks_mut(16).zip(probes.chunks(16)) {
                    for &x in pc {
                        let t = (x.wrapping_sub(mn) >> sh) as usize;
                        unsafe { _mm_prefetch(idx.as_ptr().wrapping_add(t) as *const i8, _MM_HINT_T0) };
                    }
                    for &x in pc {
                        if x >= mn && x <= mx {
                            let t = ((x - mn) >> sh) as usize;
                            let (lo, hi) = (idx[t] as usize, idx[t + 1] as usize);
                            unsafe {
                                _mm_prefetch(keys.as_ptr().wrapping_add((lo + hi) / 2) as *const i8, _MM_HINT_T0);
                                _mm_prefetch(keys.as_ptr().wrapping_add(lo) as *const i8, _MM_HINT_T0);
                            }
                        }
                    }
                    for (o, &x) in oc.iter_mut().zip(pc.iter()) {
                        *o = one(x, &idx);
                    }
                }
            }
            note = format!("rbits={}", rbits);
        }
        "lp" | "lppf" | "lppart" => {
            let load = if param == 0 { 60 } else { param };
            let ns = n * 100 / load;
            let t = Lp::new(ns);
            for (&k, &v) in keys.iter().zip(vals.iter()) {
                unsafe { t.add_at(fr(hash(k), ns), k, v) };
            }
            bpk = ns as f64 * 12.0 / n as f64;
            note = format!("load={}", load);
            b.start();
            unsafe {
                if method == "lp" {
                    for (o, &x) in out.iter_mut().zip(probes.iter()) {
                        *o = t.get_at(fr(hash(x), ns), x);
                    }
                } else if method == "lppf" {
                    let mut idx = [0usize; 64];
                    let pfb = std::env::var("PFB").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(16).min(64);
                    for (oc, pc) in out.chunks_mut(pfb).zip(probes.chunks(pfb)) {
                        for (j, &x) in pc.iter().enumerate() {
                            idx[j] = fr(hash(x), ns);
                            t.pf(idx[j]);
                        }
                        for (j, &x) in pc.iter().enumerate() {
                            oc[j] = t.get_at(idx[j], x);
                        }
                    }
                } else {
                    // Partition the probes by the top 12 hash bits (write-combining), probe each partition, scatter back.
                    let bits = 12u32;
                    let nb = 1usize << bits;
                    let mut pr: ABuf<R16> = ABuf::new(np, false);
                    for (i, (o, &x)) in pr.m().iter_mut().zip(probes.iter()).enumerate() {
                        *o = R16 { k: x, v: 0.0, p: i as u32 };
                    }
                    let fh = |k: u64| (hash(k) >> (64 - bits)) as usize;
                    let starts = hist_starts(pr.s(), nb, &fh);
                    let dst: ABuf<R16> = ABuf::new(np, false);
                    scatter_wc(pr.s(), dst.p, &starts, &fh);
                    for r in dst.s() {
                        *out.get_unchecked_mut(r.p as usize) = t.get_at(fr(hash(r.k), ns), r.k);
                    }
                }
            }
        }
        "smj" => {
            b.start();
            let mut pr: ABuf<P16> = ABuf::new(np, false);
            for (i, (o, &x)) in pr.m().iter_mut().zip(probes.iter()).enumerate() {
                *o = P16 { k: x, i: i as u32, p: 0 };
            }
            let mut tmp: ABuf<P16> = ABuf::new(np, false);
            let t1 = Instant::now();
            let bits = if param == 0 { 8 } else { param as u32 };
            lsd_radix(pr.m(), tmp.m(), bits);
            let ts = t1.elapsed().as_secs_f64();
            let mut j = 0usize;
            unsafe {
                for p in pr.s() {
                    let x = p.k;
                    while j < n && *keys.get_unchecked(j) < x {
                        j += 1;
                    }
                    *out.get_unchecked_mut(p.i as usize) = if j < n && *keys.get_unchecked(j) == x { *vals.get_unchecked(j) } else { 0.0 };
                }
            }
            note = format!("sort_ns={:.2} join_ns={:.2}", ts * 1e9 / np as f64, (t1.elapsed().as_secs_f64() - ts) * 1e9 / np as f64);
        }
        "qt" => {
            // Quotient table: keys in hash order, bucket index on the top kb bits, remainder in rbytes bytes, then the f32.
            let kb = (n / 6).next_power_of_two().trailing_zeros().max(8);
            let rbits = 64 - kb;
            let rbytes = ((rbits + 7) / 8) as usize;
            let rs = rbytes + 4;
            let rmask = if rbits == 64 { u64::MAX } else { (1u64 << rbits) - 1 };
            let mut hv: Vec<(u64, f32)> = keys.par_iter().zip(vals.par_iter()).map(|(&k, &v)| (hash(k), v)).collect();
            hv.par_sort_unstable_by_key(|e| e.0);
            let nbk = 1usize << kb;
            let mut idx = vec![0u32; nbk + 2];
            let mut rec: ABuf<u8> = ABuf::new(n * rs + 16, true);
            for (i, &(h, v)) in hv.iter().enumerate() {
                idx[(h >> rbits) as usize + 1] += 1;
                unsafe {
                    let p = rec.p.add(i * rs);
                    std::ptr::copy_nonoverlapping((h & rmask).to_le_bytes().as_ptr(), p, rbytes);
                    (p.add(rbytes) as *mut f32).write_unaligned(v);
                }
            }
            for t in 0..nbk {
                idx[t + 1] += idx[t];
            }
            drop(hv);
            let _ = rec.m();
            bpk = rs as f64 + (nbk as f64 * 4.0) / n as f64;
            note = format!("kb={} rbytes={}", kb, rbytes);
            let bmask = if rbytes == 8 { u64::MAX } else { (1u64 << (8 * rbytes)) - 1 };
            b.start();
            let mut hs = [0u64; 16];
            let mut ss = [(0u32, 0u32); 16];
            unsafe {
                for (oc, pc) in out.chunks_mut(16).zip(probes.chunks(16)) {
                    for (j, &x) in pc.iter().enumerate() {
                        hs[j] = hash(x);
                        _mm_prefetch(idx.as_ptr().add((hs[j] >> rbits) as usize) as *const i8, _MM_HINT_T0);
                    }
                    for j in 0..pc.len() {
                        let t = (hs[j] >> rbits) as usize;
                        ss[j] = (*idx.get_unchecked(t), *idx.get_unchecked(t + 1));
                        let p = rec.p.add(ss[j].0 as usize * rs);
                        _mm_prefetch(p as *const i8, _MM_HINT_T0);
                        _mm_prefetch(p.add(63) as *const i8, _MM_HINT_T0);
                    }
                    for j in 0..pc.len() {
                        let rem = hs[j] & rmask;
                        let mut r = 0.0f32;
                        for i in ss[j].0 as usize..ss[j].1 as usize {
                            let p = rec.p.add(i * rs);
                            if (p as *const u64).read_unaligned() & bmask == rem {
                                r = (p.add(rbytes) as *const f32).read_unaligned();
                                break;
                            }
                        }
                        oc[j] = r;
                    }
                }
            }
        }
        _ => panic!("unknown look method"),
    }
    let mut found = 0u64;
    let mut sum = 0f64;
    for &o in &out {
        found += (o != 0.0) as u64;
        sum += o as f64;
    }
    b.stop(method, np, 1, &format!("set={} found={} sum={:.0} bytes_per_key={:.2} {}", n, found, sum, bpk, note));
}

// ---------- bytes ----------
fn run_bytes(b: &mut Bench, s: usize, cl: bool) {
    let npre = ((s as u64) / 4096).max(1);
    let mut keys: Vec<u64> = (0..s as u64).into_par_iter().map(|j| key_of(j, cl, npre)).collect();
    keys.par_sort_unstable();
    keys.dedup();
    let n = keys.len();
    let (mn, mx) = (keys[0], keys[n - 1]);
    // (i) raw
    b.start();
    let mut sum = 0u64;
    for &k in &keys {
        sum = sum.wrapping_add(k);
    }
    b.stop("raw_u64", n, 1, &format!("bits_per_key=64.00 sum={:016x}", sum));
    // (ii) delta + variable-length bytes
    let mut vb: Vec<u8> = Vec::with_capacity(n * 10 + 16);
    let mut prev = 0u64;
    for &k in &keys {
        let mut dlt = k - prev;
        prev = k;
        while dlt >= 0x80 {
            vb.push(dlt as u8 | 0x80);
            dlt >>= 7;
        }
        vb.push(dlt as u8);
    }
    let vlen = vb.len();
    vb.extend_from_slice(&[0u8; 16]);
    b.start();
    let mut sum2 = 0u64;
    let mut cur = 0u64;
    let mut p = 0usize;
    unsafe {
        while p < vlen {
            let mut d = 0u64;
            let mut sh = 0;
            loop {
                let by = *vb.get_unchecked(p);
                p += 1;
                d |= ((by & 0x7f) as u64) << sh;
                if by < 0x80 {
                    break;
                }
                sh += 7;
            }
            cur = cur.wrapping_add(d);
            sum2 = sum2.wrapping_add(cur);
        }
    }
    b.stop("delta_varint", n, 1, &format!("bits_per_key={:.2} ok={}", vlen as f64 * 8.0 / n as f64, sum2 == sum));
    // (iii) prefix index on the high bits, low bits in 4 or 5 bytes
    let rb = 64 - (mx - mn).leading_zeros();
    for lowbytes in [4usize, 5] {
        let lowbits = (8 * lowbytes) as u32;
        let pb = rb.saturating_sub(lowbits);
        if pb > 28 {
            println!("RESULT {} prefix_low{}B   skipped: index of 2^{} entries is larger than the keys", b.tag, lowbytes, pb);
            continue;
        }
        let nb = 1usize << pb;
        let mut idx = vec![0u32; nb + 1];
        let mut low: Vec<u8> = vec![0u8; n * lowbytes + 16];
        let lmask = (1u64 << lowbits) - 1;
        for (i, &k) in keys.iter().enumerate() {
            let x = k - mn;
            idx[(x >> lowbits) as usize + 1] += 1;
            low[i * lowbytes..i * lowbytes + lowbytes].copy_from_slice(&(x & lmask).to_le_bytes()[..lowbytes]);
        }
        for t in 0..nb {
            idx[t + 1] += idx[t];
        }
        b.start();
        let mut sum3 = 0u64;
        unsafe {
            for t in 0..nb {
                let hi = mn + ((t as u64) << lowbits);
                for i in idx[t] as usize..idx[t + 1] as usize {
                    let l = (low.as_ptr().add(i * lowbytes) as *const u64).read_unaligned() & lmask;
                    sum3 = sum3.wrapping_add(hi + l);
                }
            }
        }
        b.stop(
            &format!("prefix_low{}B", lowbytes),
            n,
            1,
            &format!("bits_per_key={:.2} prefix_bits={} ok={}", (n * lowbytes + nb * 4) as f64 * 8.0 / n as f64, pb, sum3 == sum),
        );
    }
    // sparse directory on the high 32 bits (size only)
    let mut dh = 1usize;
    for i in 1..n {
        dh += ((keys[i] >> 32) != (keys[i - 1] >> 32)) as usize;
    }
    println!("RESULT {} sparse_hi32     bits_per_key={:.2} distinct_hi32={} (size only, 4 B low + 8 B per distinct prefix)", b.tag, (n * 4 + dh * 8) as f64 * 8.0 / n as f64, dh);
    // (iv) Elias-Fano on key - min
    let u = (mx - mn) as u128 + 1;
    let l = (127 - (u / n as u128).max(1).leading_zeros()) as u32;
    let hbits = n as u64 + ((mx - mn) >> l) + 1;
    let mut high = vec![0u64; (hbits as usize + 63) / 64 + 1];
    let mut lowv: Vec<u8> = vec![0u8; (n * l as usize + 7) / 8 + 16];
    let lmask = if l == 0 { 0 } else { (1u64 << l) - 1 };
    for (i, &k) in keys.iter().enumerate() {
        let x = k - mn;
        let hp = (x >> l) + i as u64;
        high[(hp >> 6) as usize] |= 1u64 << (hp & 63);
        let bp = i * l as usize;
        unsafe {
            let q = lowv.as_mut_ptr().add(bp >> 3) as *mut u64;
            q.write_unaligned(q.read_unaligned() | ((x & lmask) << (bp & 7)));
        }
    }
    b.start();
    let mut sum4 = 0u64;
    let mut i = 0usize;
    unsafe {
        for (wi, &w0) in high.iter().enumerate() {
            let mut w = w0;
            while w != 0 {
                let t = w.trailing_zeros() as usize;
                let hi = (wi * 64 + t - i) as u64;
                let bp = i * l as usize;
                let lo = ((lowv.as_ptr().add(bp >> 3) as *const u64).read_unaligned() >> (bp & 7)) & lmask;
                sum4 = sum4.wrapping_add(mn + ((hi << l) | lo));
                i += 1;
                w &= w - 1;
            }
        }
    }
    b.stop("elias_fano", n, 1, &format!("bits_per_key={:.2} low_bits={} ok={}", (hbits as f64 + n as f64 * l as f64) / n as f64, l, sum4 == sum));
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    HUGE_ON.store(huge(), std::sync::atomic::Ordering::Relaxed);
    let perf = Perf::new();
    let mut b = Bench { perf, cpu0: (0.0, 0.0), busy0: 0.0, t0: Instant::now(), c0: [0; 3], rss0: 0, tag: String::new() };
    let cl = |s: &str| s == "clus";
    match a[1].as_str() {
        "agg" => {
            let n: usize = a[3].parse::<f64>().unwrap() as usize;
            let param = a.get(5).map(|s| s.parse().unwrap()).unwrap_or(0);
            b.tag = format!("agg n={} {} huge={}", a[3], a[4], huge() as u8);
            run_agg(&mut b, &a[2], n, cl(&a[4]), param);
        }
        "look" => {
            let n: usize = a[3].parse::<f64>().unwrap() as usize;
            let param = a.get(5).map(|s| s.parse().unwrap()).unwrap_or(0);
            b.tag = format!("look set={} {} huge={}", a[3], a[4], huge() as u8);
            run_look(&mut b, &a[2], n, cl(&a[4]), param);
        }
        "bytes" => {
            let n: usize = a[2].parse::<f64>().unwrap() as usize;
            b.tag = format!("bytes set={} {}", a[2], a[3]);
            run_bytes(&mut b, n, cl(&a[3]));
        }
        _ => panic!("usage"),
    }
}
