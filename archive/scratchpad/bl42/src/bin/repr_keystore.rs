//! repr_keystore KEYS [TABLE] (data agent 2026-11-24, round 4: the play-time store of a kept board set)
//! KEYS: raw little-endian u64 boards (any order, duplicates allowed). Measures, on the sorted distinct keys:
//!  - a sorted u64 array with binary search (8 bytes a key, the baseline);
//!  - Elias-Fano over the raw u64 keys (exact membership and rank);
//!  - Elias-Fano over a dense state index (TABLE given: a blku mask dir that locates every key; the index is the table's own
//!    offset(family, layer) + rank(h, content) * nl + arrangement, so the universe is the table's state count);
//!  - a minimal perfect hash (BBHash, gamma 2) plus an 8- or 16-bit fingerprint per key (membership up to a false-positive
//!    rate 2^-f, measured on non-member boards one tile away from members).
//! Lookup time: warm (4,096 member keys queried over and over, all in cache) and from DRAM (a 96 MB buffer is streamed before
//! each single query, so the structure is out of cache). Each lookup returns the key's rank, the index into a value array.
use g2048::blku::UMask;
use std::time::Instant;
#[inline(always)] fn mix(mut x: u64) -> u64 { x ^= x >> 30; x = x.wrapping_mul(0xbf58476d1ce4e5b9); x ^= x >> 27; x = x.wrapping_mul(0x94d049bb133111eb); x ^ (x >> 31) }
struct Ef { l: u32, n: usize, max: u64, low: Vec<u64>, up: Vec<u64>, s0: Vec<u32> }
impl Ef {
    fn new(v: &[u64]) -> Ef { let n = v.len(); let u = v[n - 1] + 1; let mut l = 0u32; while l < 63 && (u >> (l + 1)) >= n as u64 { l += 1; }
        let nup = n + (u >> l) as usize + 2; let mut up = vec![0u64; nup / 64 + 2]; let mut low = vec![0u64; (n * l as usize) / 64 + 2];
        for (i, &x) in v.iter().enumerate() { let p = (x >> l) as usize + i; up[p / 64] |= 1 << (p % 64);
            if l > 0 { let lo = x & ((1u64 << l) - 1); let b = i * l as usize; low[b / 64] |= lo << (b % 64); if b % 64 + l as usize > 64 { low[b / 64 + 1] |= lo >> (64 - b % 64); } } }
        let mut s0 = Vec::new(); let mut z = 0usize; for p in 0..nup { if up[p / 64] >> (p % 64) & 1 == 0 { if z % 256 == 0 { s0.push(p as u32); } z += 1; } }
        Ef { l, n, max: v[n - 1], low, up, s0 } }
    fn bytes(&self) -> usize { 8 * (self.low.len() + self.up.len()) + 4 * self.s0.len() }
    #[inline(always)] fn lo(&self, i: usize) -> u64 { if self.l == 0 { return 0; } let b = i * self.l as usize; let w = b / 64; let o = b % 64;
        let mut x = self.low[w] >> o; if o + self.l as usize > 64 { x |= self.low[w + 1] << (64 - o); } x & ((1u64 << self.l) - 1) }
    // position of zero number k (0-indexed)
    #[inline(always)] fn select0(&self, k: usize) -> usize { let mut p = self.s0[k / 256] as usize; let mut left = k % 256;
        let mut w = p / 64; let mut word = !self.up[w] & (!0u64 << (p % 64));
        loop { let c = word.count_ones() as usize; if c > left { return w * 64 + unsafe { std::arch::x86_64::_pdep_u64(1u64 << left, word) }.trailing_zeros() as usize; } left -= c; w += 1; word = !self.up[w]; p = w * 64; let _ = p; } }
    #[inline(always)] fn find(&self, x: u64) -> Option<usize> { let hb = (x >> self.l) as usize; let lx = x & if self.l == 0 { 0 } else { (1u64 << self.l) - 1 };
        if x > self.max { return None; }
        // the bucket of high part hb is the run of ones between zero hb-1 and zero hb; keys cluster, so binary search its lows
        let start = if hb == 0 { 0 } else { self.select0(hb - 1) + 1 }; let end = self.select0(hb);
        let (mut lo, mut hi) = (start - hb, end - hb); while lo < hi { let mid = (lo + hi) / 2; if self.lo(mid) < lx { lo = mid + 1; } else { hi = mid; } }
        if lo < end - hb && self.lo(lo) == lx { Some(lo) } else { None } }
}
struct Mph { lv: Vec<(Vec<u64>, Vec<u32>, usize)>, rest: std::collections::HashMap<u64, usize>, fp: Vec<u16> }
impl Mph {
    fn new(keys: &[u64], gamma: f64) -> Mph { let mut cur: Vec<u64> = keys.to_vec(); let mut lv = Vec::new(); let mut base = 0usize;
        for level in 0..12u64 { if cur.is_empty() { break; } let m = (((cur.len() as f64 * gamma) as usize).max(64) + 63) / 64 * 64;
            let (mut a, mut c) = (vec![0u64; m / 64], vec![0u64; m / 64]);
            for &k in &cur { let h = (mix(k ^ level.wrapping_mul(0x9e3779b97f4a7c15)) % m as u64) as usize; if a[h / 64] >> (h % 64) & 1 == 1 { c[h / 64] |= 1 << (h % 64); } else { a[h / 64] |= 1 << (h % 64); } }
            for i in 0..a.len() { a[i] &= !c[i]; }
            let mut rk = Vec::with_capacity(a.len() / 8 + 1); let mut acc = 0u32; for (i, w) in a.iter().enumerate() { if i % 8 == 0 { rk.push(acc); } acc += w.count_ones(); }
            let next: Vec<u64> = cur.iter().copied().filter(|&k| { let h = (mix(k ^ level.wrapping_mul(0x9e3779b97f4a7c15)) % m as u64) as usize; a[h / 64] >> (h % 64) & 1 == 0 }).collect();
            let placed = cur.len() - next.len(); lv.push((a, rk, base)); base += placed; cur = next; }
        let rest = cur.iter().enumerate().map(|(i, &k)| (k, base + i)).collect();
        let mut m = Mph { lv, rest, fp: vec![0; keys.len()] }; for &k in keys { let s = m.slot(k); m.fp[s] = (mix(k ^ 0x5bd1e995) >> 48) as u16; } m }
    #[inline(always)] fn slot(&self, k: u64) -> usize { for (level, (a, rk, base)) in self.lv.iter().enumerate() { let m = a.len() * 64;
            let h = (mix(k ^ (level as u64).wrapping_mul(0x9e3779b97f4a7c15)) % m as u64) as usize; let w = h / 64;
            if a[w] >> (h % 64) & 1 == 1 { let mut r = rk[w / 8] as usize; for j in (w / 8 * 8)..w { r += a[j].count_ones() as usize; } r += (a[w] & ((1u64 << (h % 64)) - 1)).count_ones() as usize; return base + r; } }
        *self.rest.get(&k).unwrap_or(&0) }
    fn bits(&self) -> usize { self.lv.iter().map(|(a, rk, _)| 64 * a.len() + 32 * rk.len()).sum::<usize>() + 128 * self.rest.len() }
    #[inline(always)] fn find(&self, k: u64, fbits: u32) -> Option<usize> { let s = self.slot(k); if s >= self.fp.len() { return None; }
        let f = (mix(k ^ 0x5bd1e995) >> 48) as u16; if (self.fp[s] ^ f) >> (16 - fbits) == 0 { Some(s) } else { None } }
}
fn tsc() -> u64 { unsafe { std::arch::x86_64::_rdtsc() } }
fn tsc_per_ns() -> f64 { static C: std::sync::OnceLock<f64> = std::sync::OnceLock::new(); *C.get_or_init(|| { let (t0, c0) = (Instant::now(), tsc()); while t0.elapsed().as_millis() < 300 {} (tsc() - c0) as f64 / t0.elapsed().as_nanos() as f64 }) }
fn time_it(name: &str, q: &[u64], ev: &mut [u64], f: &dyn Fn(u64) -> usize) {
    if std::env::var("KS_NOTIME").is_ok() { return; }
    // warm: the first 4096 queries over and over
    let hot: Vec<u64> = q.iter().take(4096).copied().collect(); let mut acc = 0usize; for &x in &hot { acc = acc.wrapping_add(f(x)); }
    let t0 = Instant::now(); let reps = 250; for _ in 0..reps { for &x in &hot { acc = acc.wrapping_add(f(x)); } } let warm = t0.elapsed().as_nanos() as f64 / (reps * hot.len()) as f64;
    // whole set: 1M random member queries, independent (throughput with the structure as cached as play would have it)
    let t0 = Instant::now(); let m = 1usize << 20; for i in 0..m { acc = acc.wrapping_add(f(q[(mix(i as u64) % q.len() as u64) as usize])); }
    let whole = t0.elapsed().as_nanos() as f64 / m as f64;
    // DRAM: stream the eviction buffer before each query, time the query alone
    let mut cold = Vec::new(); let mut sink = 0u64;
    for &x in q.iter().skip(4096).take(1500) { for i in (0..ev.len()).step_by(8) { ev[i] = ev[i].wrapping_add(1); sink = sink.wrapping_add(ev[i]); }
        std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst); let c0 = tsc(); acc = acc.wrapping_add(f(x)); let c1 = tsc(); cold.push((c1 - c0) as f64 / tsc_per_ns()); }
    let c0 = tsc(); let e = (tsc() - c0) as f64 / tsc_per_ns(); cold.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("  {name}: warm {warm:.1} ns, random over the whole set {whole:.1} ns, after a cache and TLB flush median {:.0} ns (90th {:.0}, timer {e:.0}) [{}]", cold[cold.len() / 2], cold[cold.len() * 9 / 10], (acc as u64 ^ sink) & 1);
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut k: Vec<u64> = std::fs::read(&a[1]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); k.sort_unstable(); k.dedup(); let n = k.len();
    // queries: members in random order, and non-members one tile change away (a nibble + 1 on a non-empty cell)
    let mut q: Vec<u64> = (0..400000).map(|i| k[(mix(i as u64 + 7) % n as u64) as usize]).collect(); q.dedup();
    let non: Vec<u64> = (0..200000).filter_map(|i| { let x = k[(mix(i as u64 + 99) % n as u64) as usize]; let c = (mix(i as u64) % 16) as u32; let e = (x >> (4 * c)) & 15; if e == 0 || e == 15 { return None; } let y = x + (1u64 << (4 * c)); if k.binary_search(&y).is_ok() { None } else { Some(y) } }).collect();
    let mut ev = vec![1u64; 12 << 20];
    println!("{n} distinct keys");
    println!("sorted u64 array: {:.3} bytes a key", 8.0); time_it("binary search", &q, &mut ev, &|x| k.binary_search(&x).unwrap_or(0));
    let t0 = Instant::now(); let ef = Ef::new(&k); println!("Elias-Fano over raw u64 (l = {} low bits): {:.3} bytes a key, built in {:.1} s", ef.l, ef.bytes() as f64 / n as f64, t0.elapsed().as_secs_f64());
    assert!(q.iter().all(|&x| ef.find(x).map(|i| k[i]) == Some(x)), "EF finds every member at its rank"); assert!(non.iter().all(|&x| ef.find(x).is_none()), "EF rejects non-members");
    time_it("EF raw", &q, &mut ev, &|x| ef.find(x).unwrap_or(0));
    if let Some(dir) = a.get(2) { let um = UMask::open(dir); let t = &um.t;
        let mut off: Vec<Vec<u64>> = Vec::new(); let mut tot = 0u64; for f in 0..t.fams.len() { let fam = &t.fams[f]; let mut o = Vec::new(); for h in 0..=fam.x.hmax { o.push(tot); tot += (fam.x.len(h) * fam.nl) as u64; } off.push(o); }
        let idx = |b: u64| -> Option<u64> { let (_, f, h, j, c, _) = t.locate(b)?; Some(off[f][h] + (t.fams[f].x.rank(h, c) * t.fams[f].nl + j) as u64) };
        let mut di: Vec<u64> = k.iter().filter_map(|&b| idx(b)).collect(); let located = di.len(); di.sort_unstable(); di.dedup();
        let efd = Ef::new(&di); println!("Elias-Fano over the table's dense index (universe {tot} states, {located} of {n} keys located, {} distinct indices, l = {}): {:.3} bytes a key",
            di.len(), efd.l, efd.bytes() as f64 / di.len() as f64);
        let qd: Vec<u64> = q.iter().copied().filter(|&b| idx(b).is_some()).collect();
        time_it("EF dense (locate + rank + EF)", &qd, &mut ev, &|x| efd.find(idx(x).unwrap()).unwrap_or(0)); }
    let t0 = Instant::now(); let m = Mph::new(&k, 2.0); let ok = { let mut s: Vec<usize> = k.iter().map(|&x| m.slot(x)).collect(); s.sort_unstable(); s.dedup(); s.len() == n && s[n - 1] == n - 1 };
    println!("minimal perfect hash (BBHash gamma 2, {} levels, {} keys in the fallback map): {:.3} bits a key, built in {:.1} s, bijective {ok}", m.lv.len(), m.rest.len(), m.bits() as f64 / n as f64, t0.elapsed().as_secs_f64());
    for fb in [8u32, 16] { let fpr = non.iter().filter(|&&x| m.find(x, fb).is_some()).count() as f64 / non.len() as f64; let miss = q.iter().filter(|&&x| m.find(x, fb).is_none()).count();
        println!("  with a {fb}-bit fingerprint: {:.3} bytes a key; false positives {:.2e} on {} non-members (expected {:.2e}); members missed {miss}", (m.bits() as f64 / n as f64 + fb as f64) / 8.0, fpr, non.len(), 2f64.powi(-(fb as i32))); }
    time_it("MPH + 16-bit fingerprint", &q, &mut ev, &|x| m.find(x, 16).unwrap_or(0));
}
