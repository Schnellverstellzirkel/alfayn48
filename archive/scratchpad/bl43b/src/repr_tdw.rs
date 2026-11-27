//! repr_tdw: the trained weights of a TD fine-tune (tdtrace) held compactly (data agent, 2026-11-21).
//!
//! A fine-tune of tables 2 to 10 from 16384 up updates only the weight slots that its training afterstates read: on the
//! block-state mix (50.1M records) that is 15.0M slots, 60 MB as f32, against 4.8 GB for the nine dense tables. TdW
//! holds the base network (the shared mapping: no private memory) and a compact array with one f32 per updated slot,
//! found through a bitmap of the slots of each trained table with a cumulative count per 64-bit word.
//! v(b) reads the compact value of an updated slot and the base value of any other slot, in the order of Net::v
//! (symmetry outer, pattern inner), so it is the value a dense copy of the network trained the same way would give, bit
//! for bit: a slot that no training afterstate reads keeps its base value in the dense copy too. update(x, step) adds
//! step to the 64 slots of x as tdtrace's loop does. write_out writes NET with the updated slots of the trained tables
//! replaced, which are the bytes the dense run writes.
use crate::net::{Net, syms};

pub struct TdW<'a> {
    pub net: &'a Net,
    np: usize, sh: usize, tl: usize,
    /// per table: None if not trained, else (bitmap word, count of set bits before it) per 64 slots
    dir: Vec<Option<Vec<(u64, u32)>>>,
    /// start of each trained table's values in `w`
    off: Vec<usize>,
    w: Vec<f32>,
}
unsafe impl Sync for TdW<'_> {}

impl<'a> TdW<'a> {
    /// the slots of every afterstate of `xs` whose table is in `train_t`, with the base values of the network
    pub fn build(net: &'a Net, train_t: &[usize], xs: impl Iterator<Item = u64>) -> TdW<'a> {
        let np = net.pats.len(); let sh = net.sh; let tl = np << sh;
        let mut bits: Vec<Option<Vec<u64>>> = (0..net.stages).map(|k| if train_t.contains(&k) { Some(vec![0u64; tl / 64]) } else { None }).collect();
        for x in xs { let base = net.stage_base(x); let k = base / tl;
            if let Some(bm) = &mut bits[k] { for s in syms(x) { for p in 0..np { let i = (p << sh) | net.index(s, p); bm[i / 64] |= 1 << (i % 64); } } } }
        let mut off = vec![0usize; net.stages]; let mut dir = Vec::new(); let mut w: Vec<f32> = Vec::new();
        for (k, b) in bits.into_iter().enumerate() {
            off[k] = w.len();
            match b { None => dir.push(None), Some(bm) => {
                let mut d = Vec::with_capacity(bm.len()); let mut c = 0u32;
                for (j, &x) in bm.iter().enumerate() { d.push((x, c));
                    let mut y = x; while y != 0 { let t = y.trailing_zeros() as usize; w.push(net.w[k * tl + 64 * j + t]); y &= y - 1; }
                    c += x.count_ones(); }
                dir.push(Some(d)); } }
        }
        TdW { net, np, sh, tl, dir, off, w }
    }
    /// updated slots in all
    pub fn len(&self) -> usize { self.w.len() }
    /// bytes held: the compact values and the directories
    pub fn bytes(&self) -> usize { 4 * self.w.len() + self.dir.iter().flatten().map(|d| 16 * d.len()).sum::<usize>() }
    #[inline(always)] fn slot(&self, k: usize, i: usize) -> Option<usize> {
        let d = self.dir[k].as_ref()?; let (x, c) = d[i / 64]; let m = 1u64 << (i % 64);
        if x & m == 0 { None } else { Some(self.off[k] + c as usize + (x & (m - 1)).count_ones() as usize) }
    }
    #[inline(always)] pub fn v(&self, b: u64) -> f32 {
        assert!(!self.net.downgrade);
        let base = self.net.stage_base(b); let k = base / self.tl;
        let mut v = 0.0;
        if self.dir[k].is_none() {
            for x in syms(b) { for p in 0..self.np { v += unsafe { *self.net.w.get_unchecked(base + ((p << self.sh) | self.net.index(x, p))) }; } }
            return v;
        }
        let wp = self.w.as_ptr();
        for x in syms(b) { for p in 0..self.np { let i = (p << self.sh) | self.net.index(x, p);
            v += match self.slot(k, i) { Some(j) => unsafe { *wp.add(j) }, None => unsafe { *self.net.w.get_unchecked(base + i) } }; } }
        v
    }
    /// add `step` to each of the 8 x np slots that x reads (lock-free, as tdtrace's dense loop); x must be a board of
    /// the set given to build
    #[inline(always)] pub fn update(&self, x: u64, step: f32) {
        let base = self.net.stage_base(x); let k = base / self.tl; let wp = self.w.as_ptr() as *mut f32;
        for s in syms(x) { for p in 0..self.np { let i = (p << self.sh) | self.net.index(s, p);
            let j = self.slot(k, i).expect("TdW::update: a board outside the training set"); unsafe { *wp.add(j) += step; } } }
    }
    /// OUT = the network file at `src` with every updated slot of the trained tables replaced by its compact value
    pub fn write_out(&self, src: &str, out: &str) {
        use std::os::unix::fs::FileExt;
        let s = std::fs::File::open(src).expect("net"); let f = std::fs::File::create(out).expect("out");
        let total = std::fs::metadata(src).unwrap().len() as usize; let ch = 64 << 20; let mut buf = vec![0u8; ch]; let mut off = 0usize;
        while off < total {
            let n = ch.min(total - off); s.read_exact_at(&mut buf[..n], off as u64).expect("read");
            let (k, i0) = (off / 4 / self.tl, (off / 4) % self.tl);
            if let Some(d) = &self.dir[k] { for i in i0..i0 + n / 4 { if let Some(j) = self.slot(k, i) { buf[4 * (i - i0)..4 * (i - i0) + 4].copy_from_slice(&self.w[j].to_le_bytes()); } let _ = d; } }
            f.write_all_at(&buf[..n], off as u64).expect("write"); f.sync_data().expect("sync"); off += n;
        }
    }
}
