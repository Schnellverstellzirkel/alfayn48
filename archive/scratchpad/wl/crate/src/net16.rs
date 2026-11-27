//! The 8x6 n-tuple network with 16-bit or 8-bit weights (file format "G2048N16", version 1).
//!
//! A weight is stored as an integer code c: w = centre + step * c. The centre is 5000.0, the value of an entry that
//! was never trained, so code 0 gives that value exactly. The window (largest |w - centre| that a code can hold) is
//! chosen per stage table from the data. An entry outside the window holds the reserved code (the lowest value of the
//! type) and its exact f32 value sits in the exception table.
//! One evaluation sums 64 codes as integers and does one multiply-add at the end. It follows the lowest code seen,
//! so one compare per evaluation tells if an exception was read. The slow path then reads the exact values.
//!
//! File layout (little-endian):
//!   0   8  magic "G2048N16"
//!   8   4  version (1)
//!   12  4  stage tables S
//!   16  4  tuples per stage table (8)
//!   20  4  cells per tuple (6)
//!   24  2  bits per entry (16 or 8)
//!   26  2  code law: 0 = linear, w = centre + step * c; 1 = quadratic, w = centre + step * c * |c|
//!   28  4  present mask: bit t is set if stage table t is in the file (the others are holes that read as code 0)
//!   32  8  per tuple, the position in the pattern string of the cell that is the lowest index digit (0 = as net.rs)
//!   40  8  offset of the entries (4096)
//!   48  8  offset of the exception table
//!   56  8  number of exceptions
//!   64  32 x S  per stage table: centre f32, step f32, first exception u64, exceptions u64, trained entries u64
//!   entries: S x 8 x 16^6 codes (i16 or u8), stage table t at entries + t * 8 * 16^6 * bits / 8
//!   exceptions: (u32 key, f32 value) each, key = t * 2^27 + index in the file order of net.rs, sorted by key
use g2048::board::*;
use g2048::net::*;
use std::io::{Read, Seek, SeekFrom, Write};

pub const MAGIC: [u8; 8] = *b"G2048N16";
pub const TL: usize = 8 << 24;          // entries of one stage table
pub const CENTRE: f32 = 5000.0;
pub const ENTRIES_AT: u64 = 4096;

/// a stored code: i16 (reserved -32768, codes -32767..32767) or u8 (reserved 0, codes 1..255 standing for -127..127)
pub trait Code: Copy + Default + Send + Sync + 'static {
    const BITS: u32; const RES: i32; const BIAS: i32; const MAXC: i32;
    fn raw(self) -> i32;
    fn from_raw(x: i32) -> Self;
}
impl Code for i16 {
    const BITS: u32 = 16; const RES: i32 = -32768; const BIAS: i32 = 0; const MAXC: i32 = 32767;
    #[inline(always)] fn raw(self) -> i32 { self as i32 }
    #[inline(always)] fn from_raw(x: i32) -> Self { x as i16 }
}
impl Code for u8 {
    const BITS: u32 = 8; const RES: i32 = 0; const BIAS: i32 = 128; const MAXC: i32 = 127;
    #[inline(always)] fn raw(self) -> i32 { self as i32 }
    #[inline(always)] fn from_raw(x: i32) -> Self { x as u8 }
}

#[derive(Clone, Debug, Default)]
pub struct StageInfo { pub centre: f32, pub step: f32, pub exc_first: u64, pub exc_n: u64, pub trained: u64 }
#[derive(Clone, Debug, Default)]
pub struct Header { pub stages: usize, pub bits: u32, pub law: u32, pub present: u32, pub low: [u8; 8], pub exc_at: u64, pub exc_n: u64, pub st: Vec<StageInfo> }

impl Header {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut h = Vec::with_capacity(64 + 32 * self.stages);
        h.extend_from_slice(&MAGIC);
        for x in [1u32, self.stages as u32, 8, 6, self.bits | self.law << 16, self.present] { h.extend_from_slice(&x.to_le_bytes()); }
        h.extend_from_slice(&self.low);
        for x in [ENTRIES_AT, self.exc_at, self.exc_n] { h.extend_from_slice(&x.to_le_bytes()); }
        for s in &self.st {
            h.extend_from_slice(&s.centre.to_le_bytes()); h.extend_from_slice(&s.step.to_le_bytes());
            for x in [s.exc_first, s.exc_n, s.trained] { h.extend_from_slice(&x.to_le_bytes()); }
        }
        assert!(h.len() as u64 <= ENTRIES_AT);
        h
    }
    pub fn read(f: &mut std::fs::File) -> Self {
        let mut b = vec![0u8; ENTRIES_AT as usize];
        f.seek(SeekFrom::Start(0)).expect("header"); f.read_exact(&mut b).expect("header");
        assert_eq!(&b[0..8], &MAGIC, "not a G2048N16 file");
        let u32at = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
        let u64at = |o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap());
        assert_eq!(u32at(8), 1, "version"); assert_eq!((u32at(16), u32at(20)), (8, 6), "not the 8x6 network");
        assert_eq!(u64at(40), ENTRIES_AT);
        let stages = u32at(12) as usize;
        let st = (0..stages).map(|t| { let o = 64 + 32 * t; StageInfo { centre: f32::from_bits(u32at(o)), step: f32::from_bits(u32at(o + 4)), exc_first: u64at(o + 8), exc_n: u64at(o + 16), trained: u64at(o + 24) } }).collect();
        Header { stages, bits: u32at(24) & 0xFFFF, law: u32at(24) >> 16, present: u32at(28), low: b[32..40].try_into().unwrap(), exc_at: u64at(48), exc_n: u64at(56), st }
    }
}

/// the index of the reordered table for file index i: the digit `low` goes to the bottom, the digits below it move up
#[inline(always)] pub fn reorder(i: usize, low: u8) -> usize {
    let lm = (1usize << (4 * (low as usize + 1))) - 1;
    (i & !lm) | ((i << 4) & lm) | ((i >> (4 * low as usize)) & 0xF)
}

/// what the converter measured on one stage table
#[derive(Clone, Debug, Default)]
pub struct ConvStat { pub table: usize, pub trained: u64, pub min: f32, pub max: f32, pub window: f32, pub step: f32, pub exc: u64, pub rms: f64 }

fn as_bytes<T>(v: &[T]) -> &[u8] { unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) } }
fn as_bytes_mut<T>(v: &mut [T]) -> &mut [u8] { unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr() as *mut u8, std::mem::size_of_val(v)) } }

/// Convert an f32 network file. One stage table (537 MB of f32) is in memory at a time.
/// `law`: 0 = linear code, 1 = quadratic code (the step grows with the weight: step * (2 |c| + 1)).
/// `pct`: the window of a stage table is that percentile of |w - 5000| over its 8 x 16^6 entries (100 = the largest,
/// no exceptions). `tables`: the stage tables to convert (empty = all). `low`: the lowest digit per tuple.
pub fn convert<C: Code>(src: &str, dst: &str, pct: f64, tables: &[usize], low: [u8; 8], law: u32) -> Vec<ConvStat> {
    let mut f = std::fs::File::open(src).expect("f32 network");
    let stages = f.metadata().expect("f32 network").len() as usize / 4 / TL;
    let tables: Vec<usize> = if tables.is_empty() { (0..stages).collect() } else { tables.to_vec() };
    let mut o = std::fs::File::create(dst).expect("output");
    let mut hd = Header { stages, bits: C::BITS, law, low, st: vec![StageInfo { centre: CENTRE, step: 1.0, ..Default::default() }; stages], ..Default::default() };
    let mut w: Vec<f32> = vec![0.0; TL]; let mut q: Vec<C> = vec![C::default(); TL];
    let mut exc: Vec<(u32, f32)> = Vec::new(); let mut stats = Vec::new();
    const NB: usize = 1 << 21;
    for &t in &tables {
        f.seek(SeekFrom::Start((4 * t * TL) as u64)).expect("seek"); f.read_exact(as_bytes_mut(&mut w)).expect("read");
        let mut hist = vec![0u64; NB]; let (mut mn, mut mx, mut trained) = (f32::MAX, f32::MIN, 0u64);
        for &x in &w { let d = (x - CENTRE).abs(); hist[(d as usize).min(NB - 1)] += 1; mn = mn.min(x); mx = mx.max(x); trained += (x != CENTRE) as u64; }
        let amax = (mx - CENTRE).abs().max((mn - CENTRE).abs());
        // the window: the upper edge of the histogram bin (width 1) where the cumulated count reaches the percentile
        let need = (pct / 100.0 * TL as f64).ceil() as u64; let (mut c, mut win) = (0u64, amax);
        if pct < 100.0 { for (b, &h) in hist.iter().enumerate() { c += h; if c >= need { if b < NB - 1 { win = ((b + 1) as f32).min(amax); } break; } } }
        let win = win.max(1.0); let step = if law == 1 { win / (C::MAXC as f32 * C::MAXC as f32) } else { win / C::MAXC as f32 }; let inv = 1.0 / step as f64;
        let e0 = exc.len(); let mut se = 0f64;
        for p in 0..8 {
            let (ws, qs) = (&w[p << 24..(p + 1) << 24], &mut q[p << 24..(p + 1) << 24]);
            for (i, &x) in ws.iter().enumerate() {
                let d = (x - CENTRE) as f64 * inv; let k = if law == 1 { d.abs().sqrt().round().copysign(d) } else { d.round() };
                let c = if k.abs() > C::MAXC as f64 || !k.is_finite() { exc.push(((t * TL + (p << 24) + i) as u32, x)); C::RES }
                    else { let e = (CENTRE + step * (if law == 1 { k * k.abs() } else { k }) as f32 - x) as f64; se += e * e; k as i32 + C::BIAS };
                qs[if low[p] == 0 { i } else { reorder(i, low[p]) }] = C::from_raw(c);
            }
        }
        o.seek(SeekFrom::Start(ENTRIES_AT + (t * TL * (C::BITS as usize / 8)) as u64)).expect("seek"); o.write_all(as_bytes(&q)).expect("write");
        hd.present |= 1 << t;
        hd.st[t] = StageInfo { centre: CENTRE, step, exc_first: e0 as u64, exc_n: (exc.len() - e0) as u64, trained };
        stats.push(ConvStat { table: t, trained, min: mn, max: mx, window: win, step, exc: (exc.len() - e0) as u64, rms: (se / TL as f64).sqrt() });
    }
    hd.exc_at = ENTRIES_AT + (stages * TL * (C::BITS as usize / 8)) as u64; hd.exc_n = exc.len() as u64;
    o.seek(SeekFrom::Start(hd.exc_at)).expect("seek");
    let mut eb = Vec::with_capacity(8 * exc.len());
    for &(k, v) in &exc { eb.extend_from_slice(&k.to_le_bytes()); eb.extend_from_slice(&v.to_le_bytes()); }
    o.write_all(&eb).expect("write"); o.set_len(hd.exc_at + eb.len() as u64).expect("len");
    o.seek(SeekFrom::Start(0)).expect("seek"); o.write_all(&hd.to_bytes()).expect("write");
    stats
}

/// The network with codes of type C. `Net16` holds i16 codes, `Net8` u8 codes.
pub struct NetQ<C: Code> {
    /// the codes, S x 8 x 16^6. Stage tables that were not loaded are untouched zero pages.
    pub q: Vec<C>,
    pub hd: Header,
    /// per stage table: 64 x centre, and the step
    pub c64: Vec<f32>, pub step: Vec<f32>,
    /// a `Net` without weights: it gives the table rule of the environment (`stage_base`)
    pub rule: Net,
    /// the digit order is the one of net.rs (one pext per index). Else two pext with `mlow` and `mrest`.
    pub ident: bool, pub mlow: [u64; 8], pub mrest: [u64; 8],
    /// the exceptions of the loaded stage tables, sorted by key, and the same in a hash table (key << 32 | f32 bits)
    pub exk: Vec<u32>, pub exv: Vec<f32>, pub hash: Vec<u64>, pub hbits: u32,
    /// how the slow path finds an exception: 0 = hash table, 1 = binary search in the sorted table
    pub exc_mode: u8,
    /// the code law of the file is the quadratic one
    pub quad: bool,
    pub loaded: Vec<usize>,
}
pub type Net16 = NetQ<i16>;
pub type Net8 = NetQ<u8>;

#[inline(always)] fn hslot(key: u32, hbits: u32) -> usize { (key.wrapping_mul(0x9E37_79B1) >> (32 - hbits)) as usize }

impl<C: Code> NetQ<C> {
    /// Load a G2048N16 file. With G2048_LOADFROM=SUM only the stage tables of `Net::tables_from_sum` are loaded.
    pub fn load(path: &str) -> Self {
        if let Some(ms) = std::env::var("G2048_LOADFROM").ok().and_then(|s| s.parse::<u64>().ok()) {
            let (n, tables) = Self::load_from_sum(path, ms);
            eprintln!("G2048_LOADFROM={ms}: tables {tables:?} of {} loaded ({} bits)", n.hd.stages, C::BITS);
            return n;
        }
        Self::load_tables(path, None)
    }
    pub fn load_from_sum(path: &str, min_sum: u64) -> (Self, Vec<usize>) {
        let hd = Header::read(&mut std::fs::File::open(path).expect("network"));
        let tables = Net::tables_from_sum(hd.stages, min_sum);
        (Self::load_tables(path, Some(&tables)), tables)
    }
    /// load the given stage tables (None = all that the file holds)
    pub fn load_tables(path: &str, tables: Option<&[usize]>) -> Self {
        let mut f = std::fs::File::open(path).expect("network");
        let hd = Header::read(&mut f);
        assert_eq!(hd.bits, C::BITS, "the file holds {}-bit entries", hd.bits);
        let all: Vec<usize> = (0..hd.stages).filter(|&t| hd.present >> t & 1 == 1).collect();
        let loaded: Vec<usize> = match tables { None => all, Some(ts) => { for &t in ts { assert!(hd.present >> t & 1 == 1, "stage table {t} is not in the file"); } ts.to_vec() } };
        let mut q: Vec<C> = vec![C::default(); hd.stages * TL];
        advise_huge(q.as_mut_ptr(), q.len());
        let eb = C::BITS as usize / 8;
        for &t in &loaded {
            f.seek(SeekFrom::Start(ENTRIES_AT + (t * TL * eb) as u64)).expect("seek");
            f.read_exact(as_bytes_mut(&mut q[t * TL..(t + 1) * TL])).expect("entries");
        }
        // the exceptions of the loaded tables
        let (mut exk, mut exv) = (Vec::new(), Vec::new());
        for &t in &loaded {
            let s = &hd.st[t]; let mut b = vec![0u8; 8 * s.exc_n as usize];
            f.seek(SeekFrom::Start(hd.exc_at + 8 * s.exc_first)).expect("seek"); f.read_exact(&mut b).expect("exceptions");
            for e in b.chunks_exact(8) { exk.push(u32::from_le_bytes(e[0..4].try_into().unwrap())); exv.push(f32::from_le_bytes(e[4..8].try_into().unwrap())); }
        }
        assert!(exk.windows(2).all(|p| p[0] < p[1]), "the exception table is not sorted");
        let hbits = (2 * exk.len().max(8)).next_power_of_two().trailing_zeros().max(4);
        let mut hash = vec![u64::MAX; 1 << hbits];
        for (&k, &v) in exk.iter().zip(&exv) {
            let mut s = hslot(k, hbits);
            while hash[s] != u64::MAX { s = (s + 1) & ((1 << hbits) - 1); }
            hash[s] = (k as u64) << 32 | v.to_bits() as u64;
        }
        // the table rule: a Net whose weights are never touched (zero pages), dropped after its self-checks
        let mut rule = Net::from_weights(vec![0.0f32; hd.stages * TL], "8x6");
        rule.w = Vec::new().into();
        let (mut mlow, mut mrest) = ([0u64; 8], [0u64; 8]);
        for p in 0..8 {
            let cell = (PATS_8X6[p].as_bytes()[hd.low[p] as usize] as char).to_digit(16).unwrap();
            mlow[p] = 0xF << (4 * cell); mrest[p] = M8[p] & !mlow[p];
        }
        let n = NetQ { q, c64: hd.st.iter().map(|s| 64.0 * s.centre).collect(), step: hd.st.iter().map(|s| s.step).collect(), rule,
            ident: hd.low == [0u8; 8], mlow, mrest, exk, exv, hash, hbits, exc_mode: 0, quad: hd.law == 1, loaded, hd };
        let mut r = Rng(0x16); for _ in 0..4096 { let x = r.next(); let (a, b) = (idx8(x), n.idx8r(x)); for p in 0..8 { assert_eq!(b[p], reorder(a[p], n.hd.low[p]), "idx8r does not match the digit order"); } }
        n
    }
    /// the 8 indices of one oriented board in the digit order of the file
    #[cfg(target_feature = "bmi2")]
    #[inline(always)] pub fn idx8r(&self, x: u64) -> [usize; 8] {
        use core::arch::x86_64::_pext_u64;
        let mut o = [0usize; 8];
        for p in 0..8 { o[p] = unsafe { _pext_u64(x, self.mlow[p]) | (_pext_u64(x, self.mrest[p]) << 4) } as usize; }
        o
    }
    #[cfg(not(target_feature = "bmi2"))]
    #[inline(always)] pub fn idx8r(&self, x: u64) -> [usize; 8] { let mut o = idx8(x); for p in 0..8 { o[p] = reorder(o[p], self.hd.low[p]); } o }
    /// the number of the stage table a board reads (the rule of `Net::stage_base`)
    #[inline(always)] pub fn table_of(&self, b: u64) -> usize { self.rule.stage_base(b) / TL }
    /// the exact value of an exception (key = t * 2^27 + index in the order of net.rs), None if the key is not one
    #[inline(always)] pub fn exception(&self, key: u32) -> Option<f32> {
        if self.exc_mode == 0 {
            let mut s = hslot(key, self.hbits);
            loop { let e = unsafe { *self.hash.get_unchecked(s) }; if e == u64::MAX { return None; } if (e >> 32) as u32 == key { return Some(f32::from_bits(e as u32)); } s = (s + 1) & ((1 << self.hbits) - 1); }
        } else { self.exk.binary_search(&key).ok().map(|j| self.exv[j]) }
    }
    /// the weight of entry i (order of net.rs: tuple << 24 | index) of stage table t
    pub fn entry(&self, t: usize, i: usize) -> f32 {
        let c = self.q[t * TL + ((i & !0xFF_FFFF) | reorder(i & 0xFF_FFFF, self.hd.low[i >> 24]))].raw();
        if c == C::RES { self.exception((t * TL + i) as u32).unwrap_or(self.hd.st[t].centre) } else { self.hd.st[t].centre + self.step[t] * self.dec(c) as f32 }
    }
}

impl<C: Code> NetQ<C> {
    /// the integer that a code stands for: the weight is centre + step * this
    #[inline(always)] fn dq<const Q: bool>(c: i32) -> i64 { let k = (c - C::BIAS) as i64; if Q { k * k.abs() } else { k } }
    #[inline(always)] pub fn dec(&self, c: i32) -> i64 { if self.quad { Self::dq::<true>(c) } else { Self::dq::<false>(c) } }
    /// The value of a board. The common path is 64 loads summed as integers and one multiply-add. The lowest code
    /// seen tells if an exception was read: then `v_slow` gives the value with the exact weights.
    #[inline(always)] pub fn v(&self, b: u64) -> f32 { if self.quad { self.v_law::<true>(b) } else { self.v_law::<false>(b) } }
    #[inline(always)] fn v_law<const Q: bool>(&self, b: u64) -> f32 {
        let base = self.rule.stage_base(b);
        let q = unsafe { self.q.as_ptr().add(base) };
        let (mut s, mut m) = (0i64, i32::MAX);
        if self.ident { for x in syms(b) { let i = idx8(x); for p in 0..8 { let c = unsafe { (*q.add((p << 24) | i[p])).raw() }; s += Self::dq::<Q>(c); m = m.min(c); } } }
        else { for x in syms(b) { let i = self.idx8r(x); for p in 0..8 { let c = unsafe { (*q.add((p << 24) | i[p])).raw() }; s += Self::dq::<Q>(c); m = m.min(c); } } }
        if m == C::RES { return self.v_slow(b, base); }
        let t = base / TL;
        unsafe { *self.c64.get_unchecked(t) + *self.step.get_unchecked(t) * s as f32 }
    }
    /// the value of a board that reads one or more exceptions
    #[inline(never)] #[cold] pub fn v_slow(&self, b: u64, base: usize) -> f32 {
        let t = base / TL; let (mut s, mut n, mut fs) = (0i64, 0i32, 0f32);
        for x in syms(b) {
            let (i, ir) = (idx8(x), self.idx8r(x));
            for p in 0..8 {
                let c = self.q[base + ((p << 24) | ir[p])].raw();
                if c == C::RES { if let Some(w) = self.exception((base + ((p << 24) | i[p])) as u32) { fs += w; n += 1; } }
                else { s += self.dec(c); }
            }
        }
        (64 - n) as f32 * self.hd.st[t].centre + self.step[t] * s as f32 + fs
    }
    /// how many of the 64 reads of a board are exceptions
    pub fn exc_reads(&self, b: u64) -> u32 {
        let base = self.rule.stage_base(b); let mut n = 0;
        for x in syms(b) { let ir = self.idx8r(x); for p in 0..8 { n += (self.q[base + ((p << 24) | ir[p])].raw() == C::RES) as u32; } }
        n
    }
    /// The values of several boards, as `Net::v_batch`: the addresses of 16 boards are computed and prefetched, then
    /// summed. The results are the same as `v`. `idx` is scratch space.
    #[inline(always)] pub fn v_batch(&self, xs: &[u64], out: &mut [f32], idx: &mut Vec<u32>) { if self.quad { self.v_batch_law::<true>(xs, out, idx) } else { self.v_batch_law::<false>(xs, out, idx) } }
    #[inline(always)] fn v_batch_law<const Q: bool>(&self, xs: &[u64], out: &mut [f32], idx: &mut Vec<u32>) {
        use core::arch::x86_64::{_mm_prefetch, _MM_HINT_T0};
        let q = self.q.as_ptr();
        if idx.len() < 64 * 16 { idx.resize(64 * 16, 0); }
        let mut bases = [0usize; 16];
        for (cx, co) in xs.chunks(16).zip(out.chunks_mut(16)) {
            let mut j = 0;
            for (k, &b) in cx.iter().enumerate() {
                let base = self.rule.stage_base(b); bases[k] = base;
                for x in syms(b) {
                    let i8 = if self.ident { idx8(x) } else { self.idx8r(x) };
                    for p in 0..8 { let i = base + ((p << 24) | i8[p]); unsafe { *idx.get_unchecked_mut(j) = i as u32; _mm_prefetch(q.add(i) as *const i8, _MM_HINT_T0); } j += 1; }
                }
            }
            for (k, o) in co.iter_mut().enumerate() {
                let (mut s, mut m) = (0i64, i32::MAX);
                for r in 0..64 { let c = unsafe { (*q.add(*idx.get_unchecked(64 * k + r) as usize)).raw() }; s += Self::dq::<Q>(c); m = m.min(c); }
                let t = bases[k] / TL;
                *o = if m == C::RES { self.v_slow(cx[k], bases[k]) } else { unsafe { *self.c64.get_unchecked(t) + *self.step.get_unchecked(t) * s as f32 } };
            }
        }
    }
}

/// Write the decoded weights of a G2048N16 file as an f32 network file (the format of `Net::load`): the same values as
/// `NetQ::entry`, in the order of net.rs. One stage table is in memory at a time. A stage table that the file does
/// not hold is written as the centre. Returns the number of stage tables.
pub fn decode<C: Code>(src: &str, dst: &str) -> usize {
    let mut f = std::fs::File::open(src).expect("network");
    let hd = Header::read(&mut f);
    assert_eq!(hd.bits, C::BITS, "the file holds {}-bit entries", hd.bits);
    let mut o = std::io::BufWriter::with_capacity(1 << 24, std::fs::File::create(dst).expect("output"));
    let mut q: Vec<C> = vec![C::default(); TL]; let mut w: Vec<f32> = vec![0.0; TL];
    for t in 0..hd.stages {
        let s = &hd.st[t];
        if hd.present >> t & 1 == 0 { for x in w.iter_mut() { *x = s.centre; } }
        else {
            f.seek(SeekFrom::Start(ENTRIES_AT + (t * TL * (C::BITS as usize / 8)) as u64)).expect("seek");
            f.read_exact(as_bytes_mut(&mut q)).expect("entries");
            for p in 0..8 {
                let (qs, ws) = (&q[p << 24..(p + 1) << 24], &mut w[p << 24..(p + 1) << 24]);
                for (i, x) in ws.iter_mut().enumerate() {
                    let c = qs[if hd.low[p] == 0 { i } else { reorder(i, hd.low[p]) }].raw();
                    let k = if hd.law == 1 { NetQ::<C>::dq::<true>(c) } else { NetQ::<C>::dq::<false>(c) };
                    *x = if c == C::RES { s.centre } else { s.centre + s.step * k as f32 };
                }
            }
            // the exceptions of this stage table take their exact values
            let mut b = vec![0u8; 8 * s.exc_n as usize];
            f.seek(SeekFrom::Start(hd.exc_at + 8 * s.exc_first)).expect("seek"); f.read_exact(&mut b).expect("exceptions");
            for e in b.chunks_exact(8) {
                let k = u32::from_le_bytes(e[0..4].try_into().unwrap()) as usize; assert_eq!(k / TL, t, "exception key");
                w[k % TL] = f32::from_le_bytes(e[4..8].try_into().unwrap());
            }
        }
        o.write_all(as_bytes(&w)).expect("write");
    }
    o.flush().expect("write");
    hd.stages
}
