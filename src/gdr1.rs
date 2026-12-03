//! GDR1: Zero-Tag GPU Direct-Rank Tablebase (1 byte/state, 0 hash collisions, 15x-16x smaller than VHT2).
//!
//! Replaces 32-bit open-addressed hash slots (VHT2: ~16 bytes/entry at 25% load, 2^-20 tag collision rate)
//! with a single contiguous flat buffer containing:
//!   1. A tiny L2-cache-resident chain-arrangement hash table (~3-4 MiB for 13,922 arrs x 8 D4 turns),
//!   2. Family metadata & per-layer direct byte offsets,
//!   3. Free-cell nibble masks (`fm`) for O(1) free-content extraction,
//!   4. Compact L2-resident combinadic ranking tables (shared by chunk length / free-cell count),
//!   5. Dense 1-byte nonlinear-quantized survival probabilities `q = round(255 * (1 - sqrt(1 - v)))`.
//!
//! Both CPU (via `Gdr1Table::probe`) and GPU CUDA kernels can read the exact same flat byte buffer
//! with zero pointer fixups and zero collisions.

use crate::blkl::{ge_mask, Val};
use crate::blkt::{fsym, hv, Blk};
use crate::blku::{tile_sum, Uni};
use std::arch::x86_64::_pext_u64;
use std::io::Write;

pub const GDR1_MAGIC: [u8; 8] = *b"GDR1TB02";

#[inline(always)]
pub fn quantize_prob_u8(v: f32) -> u8 {
    let vc = v.clamp(0.0, 1.0);
    ((1.0 - (1.0 - vc).sqrt()) * 255.0).round().clamp(0.0, 255.0) as u8
}

#[inline(always)]
pub fn dequantize_prob_u8(q: u8) -> f32 {
    if q == 255 {
        1.0
    } else if q == 0 {
        0.0
    } else {
        let d = (255.0 - q as f32) * (1.0 / 255.0);
        1.0 - d * d
    }
}

/// Streaming writer invoked from `blkud --gdr1out PATH`.
/// Pre-computes exact layer offsets so every layer's 1-byte values can be streamed straight into
/// the exact position inside `data` without storing any tags or sorting.
pub struct Gdr1Builder {
    pub path: String,
    pub g: u32,
    pub smin: u64,
    pub smax: u64,
    pub all_smin: u64,
    pub hcap: u32,
    pub core_only: bool,
    /// Per original family `f`: `cs` (chain tile sum).
    fam_cs: Vec<u64>,
    /// Per original family `f`: ordered original arrangement indices (`0..nl_core` are core, `nl_core..nl_kept` are non-core).
    kept_order: Vec<Vec<usize>>,
    /// Per original family `f`: number of core arrangements kept (stride when `s < all_smin`).
    nl_core: Vec<usize>,
    /// Per original family `f`: total kept arrangements (stride when `s >= all_smin`).
    nl_kept: Vec<usize>,
    /// Per original family `f`: per half-sum `h in 0..=hcap`, byte offset in `data` (u64::MAX if absent).
    layer_off: Vec<Vec<u64>>,
    /// Dense 1-byte payload (`data.len() == exact stored states`).
    data: Vec<u8>,
}

impl Gdr1Builder {
    pub fn new(
        path: String,
        t: &Uni,
        smin: u64,
        smax: u64,
        all_smin: u64,
        core_only: bool,
        core_flags: &[Vec<bool>],
    ) -> Self {
        assert_eq!(t.gsteps.len(), 1, "GDR1 currently supports single-regime solves");
        let g = t.g as u32;
        let hcap = t.hcaps[0] as u32;
        let nf = t.fams.len();
        let all_smin_eff = if core_only { smax.saturating_add(2) } else { all_smin.max(smin) };
        let mut fam_cs = Vec::with_capacity(nf);
        let mut kept_order = Vec::with_capacity(nf);
        let mut nl_core = Vec::with_capacity(nf);
        let mut nl_kept = Vec::with_capacity(nf);
        let mut layer_off = Vec::with_capacity(nf);
        let mut cursor = 0u64;

        for f in 0..nf {
            let fam = &t.fams[f];
            fam_cs.push(fam.cs);
            let mut order = Vec::new();
            let mut ncore = 0usize;
            if all_smin_eff <= smin {
                // Single-tier full mode: keep all arrangements in native order (fast memcpy path)
                for l in 0..fam.nl {
                    order.push(l);
                }
                ncore = fam.nl;
            } else {
                // Core arrangements first (0..ncore)
                for l in 0..fam.nl {
                    if core_flags[f][l] {
                        order.push(l);
                        ncore += 1;
                    }
                }
                // Non-core arrangements second (ncore..cnt) if all_smin_eff <= smax
                if !core_only && all_smin_eff <= smax {
                    for l in 0..fam.nl {
                        if !core_flags[f][l] {
                            order.push(l);
                        }
                    }
                }
            }
            let cnt = order.len();
            let mut loff = vec![u64::MAX; hcap as usize + 1];
            if cnt > 0 {
                let mut s = smin & !1;
                while s <= smax {
                    let stride = if s >= all_smin_eff { cnt } else { ncore };
                    if stride > 0 {
                        if let Some(h) = t.layer(f, s) {
                            let nlen = fam.x.len(h);
                            if nlen > 0 && h <= hcap as usize {
                                loff[h] = cursor;
                                cursor += (nlen as u64) * (stride as u64);
                            }
                        }
                    }
                    s += 2;
                }
            }
            kept_order.push(order);
            nl_core.push(ncore);
            nl_kept.push(cnt);
            layer_off.push(loff);
        }

        println!(
            "--gdr1out: allocating {} states ({:.3} GiB @ 1 B/state, zero tags/collisions) for sums {smin}..={smax} (all_smin={all_smin_eff}, core_only={core_only}) -> {path}",
            cursor,
            cursor as f64 / (1024.0 * 1024.0 * 1024.0)
        );
        Gdr1Builder {
            path,
            g,
            smin,
            smax,
            all_smin: all_smin_eff,
            hcap,
            core_only,
            fam_cs,
            kept_order,
            nl_core,
            nl_kept,
            layer_off,
            data: vec![0u8; cursor as usize],
        }
    }

    pub fn write_layer<T: Val>(&mut self, f: usize, h: usize, nl_orig: usize, nlen: usize, v0: &[T]) {
        if h > self.hcap as usize {
            return;
        }
        let off = self.layer_off[f][h];
        if off == u64::MAX {
            return;
        }
        let s = self.fam_cs[f] + 2 * (h as u64);
        let stride = if s >= self.all_smin { self.nl_kept[f] } else { self.nl_core[f] };
        if stride == 0 {
            return;
        }
        let base = off as usize;
        let order = &self.kept_order[f];
        if stride == nl_orig && self.all_smin <= self.smin {
            // Fast dense copy: native order, all arrangements kept!
            let dst = &mut self.data[base..base + nlen * nl_orig];
            for (o, x) in dst.iter_mut().zip(v0.iter()) {
                *o = quantize_prob_u8(x.f());
            }
        } else {
            let sel = &order[..stride];
            for p in 0..nlen {
                let src_row = &v0[p * nl_orig..(p + 1) * nl_orig];
                let dst_row = &mut self.data[base + p * stride..base + (p + 1) * stride];
                for (kl, &ol) in sel.iter().enumerate() {
                    dst_row[kl] = quantize_prob_u8(src_row[ol].f());
                }
            }
        }
    }

    pub fn save(self, t: &Uni) -> std::io::Result<()> {
        let g = self.g as usize;
        let hcap = self.hcap as usize;
        // Collect compact non-empty families
        let mut active_fams: Vec<usize> = (0..t.fams.len())
            .filter(|&f| self.nl_kept[f] > 0 && self.layer_off[f].iter().any(|&o| o != u64::MAX))
            .collect();
        let nf = active_fams.len();

        // Build compact arrangement list + fm array + L2-resident arrangement hash table
        let mut arr_fm: Vec<u64> = Vec::new();
        let mut fam_meta: Vec<(u32, u32, u32, u32, u32)> = Vec::with_capacity(nf); // (cs, n_free, nl, nl_core, fm_base)
        let mut fam_loff: Vec<&[u64]> = Vec::with_capacity(nf);
        let mut total_arrs = 0usize;
        for &of in &active_fams {
            let fam = &t.fams[of];
            let fm_base = arr_fm.len() as u32;
            for &ol in &self.kept_order[of] {
                arr_fm.push(fam.x.fm[ol]);
            }
            let nl = self.nl_kept[of] as u32;
            let ncore = self.nl_core[of] as u32;
            fam_meta.push((fam.cs as u32, fam.x.n as u32, nl, ncore, fm_base));
            fam_loff.push(&self.layer_off[of]);
            total_arrs += nl as usize;
        }

        // Open-addressed arrangement hash table: 16 * total_arrs slots (each 16 bytes: u64 key + u32 val + u32 pad)
        let hcap_slots = (16 * total_arrs).next_power_of_two().max(64);
        let hmask = (hcap_slots - 1) as u64;
        let mut hkeys = vec![u64::MAX; hcap_slots];
        let mut hvals = vec![0u32; hcap_slots];
        for (cf, &of) in active_fams.iter().enumerate() {
            let fam = &t.fams[of];
            for (cl, &ol) in self.kept_order[of].iter().enumerate() {
                let a = fam.arr[ol];
                for s in 0..8usize {
                    let turned = fsym(a, s);
                    let inv = (0..8usize).find(|&q| fsym(turned, q) == a).unwrap();
                    let mut p = (turned.wrapping_mul(0x9E3779B97F4A7C15) >> 20) as usize & (hmask as usize);
                    loop {
                        if hkeys[p] == turned {
                            break;
                        }
                        if hkeys[p] == u64::MAX {
                            hkeys[p] = turned;
                            assert!(cf < 4096 && cl < 131072 && inv < 8);
                            hvals[p] = ((cf as u32) << 20) | ((cl as u32) << 3) | (inv as u32);
                            break;
                        }
                        p = (p + 1) & (hmask as usize);
                    }
                }
            }
        }

        // Serialize into a clean 8-byte-aligned flat file (GDR1TB02):
        // Header (72 bytes):
        //   magic(8), g(4), smin(4), smax(4), nfams(4), hcap(4), hmask(4), total_arrs(4),
        //   data_bytes(8), off_hash(8), off_fams(8), off_data(8), all_smin(4)
        let fam_rec_bytes = 20 + (hcap + 1) * 8;
        let off_hash = 72u64;
        let off_fams = off_hash + (hcap_slots as u64) * 16;
        let off_fm = off_fams + (nf as u64) * (fam_rec_bytes as u64);
        let off_data = off_fm + (arr_fm.len() as u64) * 8;

        let mut fh = std::io::BufWriter::with_capacity(1 << 22, std::fs::File::create(&self.path)?);
        fh.write_all(&GDR1_MAGIC)?;
        fh.write_all(&self.g.to_le_bytes())?;
        fh.write_all(&(self.smin as u32).to_le_bytes())?;
        fh.write_all(&(self.smax as u32).to_le_bytes())?;
        fh.write_all(&(nf as u32).to_le_bytes())?;
        fh.write_all(&self.hcap.to_le_bytes())?;
        fh.write_all(&(hmask as u32).to_le_bytes())?;
        fh.write_all(&(total_arrs as u32).to_le_bytes())?;
        fh.write_all(&(self.data.len() as u64).to_le_bytes())?;
        fh.write_all(&off_hash.to_le_bytes())?;
        fh.write_all(&off_fams.to_le_bytes())?;
        fh.write_all(&off_data.to_le_bytes())?;
        fh.write_all(&(self.all_smin as u32).to_le_bytes())?;

        // Hash slots (16 bytes each: key u64, val u32, pad u32)
        for i in 0..hcap_slots {
            fh.write_all(&hkeys[i].to_le_bytes())?;
            fh.write_all(&hvals[i].to_le_bytes())?;
            fh.write_all(&0u32.to_le_bytes())?;
        }
        // Family headers + layer offsets
        for i in 0..nf {
            let (cs, n_free, nl, ncore, fm_base) = fam_meta[i];
            fh.write_all(&cs.to_le_bytes())?;
            fh.write_all(&n_free.to_le_bytes())?;
            fh.write_all(&nl.to_le_bytes())?;
            fh.write_all(&ncore.to_le_bytes())?;
            fh.write_all(&fm_base.to_le_bytes())?;
            for &lo in fam_loff[i] {
                fh.write_all(&lo.to_le_bytes())?;
            }
        }
        // Free-cell masks
        for &m in &arr_fm {
            fh.write_all(&m.to_le_bytes())?;
        }
        // Dense 1-byte data
        fh.write_all(&self.data)?;
        fh.flush()?;

        let total_bytes = off_data + self.data.len() as u64;
        let overhead_mb = (off_data as f64) / (1024.0 * 1024.0);
        println!(
            "--gdr1out: saved {} states across {} arrs ({} fams) -> {} ({:.3} GiB total, index overhead {:.2} MiB = {:.3}%)",
            self.data.len(),
            total_arrs,
            nf,
            self.path,
            total_bytes as f64 / (1024.0 * 1024.0 * 1024.0),
            overhead_mb,
            100.0 * (off_data as f64) / (total_bytes.max(1) as f64)
        );
        let _ = (g, &mut active_fams);
        Ok(())
    }
}

/// Shared combinadic ranker for a fixed `(g, n_free)` (tiny: < 400 KB, L2-resident on both CPU & GPU).
pub struct Ranker {
    pub m: usize,
    pub hs: Vec<Vec<u16>>,
    pub idx: Vec<Vec<u32>>,
    pub t: Vec<Vec<u64>>,
    pub pre: Vec<Vec<u64>>,
    pub w: Vec<usize>,
    pub hmax: usize,
}

impl Ranker {
    pub fn new(g: usize, n: usize) -> Self {
        let m = (n + 3) / 4;
        let top = hv(g - 1);
        let (mut hs, mut idx, mut lists) = (Vec::new(), Vec::new(), Vec::new());
        for j in 0..m {
            let len = (n - 4 * j).min(4);
            let vm = len * top;
            let mut h = vec![u16::MAX; 1 << 16];
            let mut ix = vec![0u32; 1 << 16];
            let mut ls: Vec<Vec<u16>> = vec![Vec::new(); vm + 1];
            for p in 0..1usize << (4 * len) {
                let mut s = 0;
                let mut ok = true;
                for i in 0..len {
                    let d = (p >> (4 * i)) & 15;
                    if d >= g {
                        ok = false;
                    }
                    s += hv(d.min(g - 1));
                }
                if ok {
                    h[p] = s as u16;
                    ix[p] = ls[s].len() as u32;
                    ls[s].push(p as u16);
                }
            }
            hs.push(h);
            idx.push(ix);
            lists.push(ls);
        }
        let hmax = n * top;
        let (mut t, mut pre, mut w): (Vec<Vec<u64>>, Vec<Vec<u64>>, Vec<usize>) = (Vec::new(), Vec::new(), Vec::new());
        for j in 0..m {
            let vm = lists[j].len() - 1;
            w.push(vm + 2);
            let mut tj = vec![0u64; hmax + 1];
            let mut pj = vec![0u64; (hmax + 1) * (vm + 2)];
            for r in 0..=hmax {
                let mut acc = 0u64;
                for v in 0..=vm {
                    pj[r * (vm + 2) + v] = acc;
                    if v <= r {
                        acc += lists[j][v].len() as u64
                            * if j == 0 {
                                (r == v) as u64
                            } else {
                                t[j - 1][r - v]
                            };
                    }
                }
                pj[r * (vm + 2) + vm + 1] = acc;
                tj[r] = acc;
            }
            t.push(tj);
            pre.push(pj);
        }
        Ranker { m, hs, idx, t, pre, w, hmax }
    }

    #[inline(always)]
    pub fn rank(&self, h: usize, c: u64) -> usize {
        unsafe {
            match self.m {
                1 => *self.idx.get_unchecked(0).get_unchecked(c as usize & 0xFFFF) as usize,
                2 => {
                    let p1 = (c >> 16) as usize & 0xFFFF;
                    let v1 = *self.hs.get_unchecked(1).get_unchecked(p1) as usize;
                    let k = *self.pre.get_unchecked(1).get_unchecked(h * *self.w.get_unchecked(1) + v1)
                        + *self.idx.get_unchecked(1).get_unchecked(p1) as u64
                            * *self.t.get_unchecked(0).get_unchecked(h - v1);
                    (k + *self.idx.get_unchecked(0).get_unchecked(c as usize & 0xFFFF) as u64) as usize
                }
                3 => {
                    let p2 = (c >> 32) as usize & 0xFFFF;
                    let v2 = *self.hs.get_unchecked(2).get_unchecked(p2) as usize;
                    let k2 = *self.pre.get_unchecked(2).get_unchecked(h * *self.w.get_unchecked(2) + v2)
                        + *self.idx.get_unchecked(2).get_unchecked(p2) as u64
                            * *self.t.get_unchecked(1).get_unchecked(h - v2);
                    let r1 = h - v2;
                    let p1 = (c >> 16) as usize & 0xFFFF;
                    let v1 = *self.hs.get_unchecked(1).get_unchecked(p1) as usize;
                    let k1 = k2
                        + *self.pre.get_unchecked(1).get_unchecked(r1 * *self.w.get_unchecked(1) + v1)
                        + *self.idx.get_unchecked(1).get_unchecked(p1) as u64
                            * *self.t.get_unchecked(0).get_unchecked(r1 - v1);
                    (k1 + *self.idx.get_unchecked(0).get_unchecked(c as usize & 0xFFFF) as u64) as usize
                }
                _ => {
                    let (mut r, mut k) = (h, 0u64);
                    for j in (1..self.m).rev() {
                        let p = (c >> (16 * j)) as usize & 0xFFFF;
                        let v = *self.hs.get_unchecked(j).get_unchecked(p) as usize;
                        k += *self.pre.get_unchecked(j).get_unchecked(r * *self.w.get_unchecked(j) + v)
                            + *self.idx.get_unchecked(j).get_unchecked(p) as u64
                                * *self.t.get_unchecked(j - 1).get_unchecked(r - v);
                        r -= v;
                    }
                    (k + *self.idx.get_unchecked(0).get_unchecked(c as usize & 0xFFFF) as u64) as usize
                }
            }
        }
    }
}

pub struct Gdr1Fam {
    pub cs: u64,
    pub n_free: usize,
    pub nl: usize,
    pub nl_core: usize,
    pub fm_base: usize,
    pub layer_off: Vec<u64>,
}

/// Zero-tag, collision-free CPU reader for `.gdr1` files.
/// Backing buffer for `Gdr1Table`: either an owned `Vec<u8>` or a caller-owned zero-copy pinned host buffer.
pub enum Gdr1Buf {
    Heap(Vec<u8>),
    External { ptr: *const u8, len: usize },
}

unsafe impl Send for Gdr1Buf {}
unsafe impl Sync for Gdr1Buf {}

impl std::ops::Deref for Gdr1Buf {
    type Target = [u8];
    #[inline(always)]
    fn deref(&self) -> &[u8] {
        match self {
            Self::Heap(v) => v.as_slice(),
            Self::External { ptr, len } => unsafe { std::slice::from_raw_parts(*ptr, *len) },
        }
    }
}

pub struct Gdr1Table {
    pub g: usize,
    pub smin: u64,
    pub smax: u64,
    pub all_smin: u64,
    pub hcap: usize,
    pub hmask: usize,
    pub hkeys: Vec<u64>,
    pub hvals: Vec<u32>,
    pub fams: Vec<Gdr1Fam>,
    pub arr_fm: Vec<u64>,
    pub rankers: Vec<Option<Ranker>>, // indexed by n_free (0..=16)
    pub data: Gdr1Buf,
}

impl Gdr1Table {
    pub fn open(path: &str) -> std::io::Result<Self> {
        Self::open_impl(path, None::<fn(usize) -> std::io::Result<*mut u8>>)
    }

    /// Stream-load a GDR1 file directly into a caller-allocated buffer (e.g., CUDA zero-copy pinned host memory),
    /// avoiding any second host copy during loading or GPU attachment!
    pub fn open_into_buf<F>(path: &str, alloc: F) -> std::io::Result<Self>
    where
        F: FnOnce(usize) -> std::io::Result<*mut u8>,
    {
        Self::open_impl(path, Some(alloc))
    }

    fn open_impl<F>(path: &str, alloc: Option<F>) -> std::io::Result<Self>
    where
        F: FnOnce(usize) -> std::io::Result<*mut u8>,
    {
        use std::io::Read as _;
        let mut fh = std::fs::File::open(path)?;
        let mut hdr = [0u8; 72];
        fh.read_exact(&mut hdr)?;
        assert!(&hdr[0..8] == &GDR1_MAGIC, "invalid GDR1 header");
        let h_u32 = |o: usize| u32::from_le_bytes(hdr[o..o + 4].try_into().unwrap());
        let h_u64 = |o: usize| u64::from_le_bytes(hdr[o..o + 8].try_into().unwrap());
        let g = h_u32(8) as usize;
        let smin = h_u32(12) as u64;
        let smax = h_u32(16) as u64;
        let nfams = h_u32(20) as usize;
        let hcap = h_u32(24) as usize;
        let hmask = h_u32(28) as usize;
        let total_arrs = h_u32(32) as usize;
        let data_bytes = h_u64(36) as usize;
        let off_hash = h_u64(44) as usize;
        let off_fams = h_u64(52) as usize;
        let off_data = h_u64(60) as usize;
        let all_smin = h_u32(68) as u64;

        let mut meta = vec![0u8; off_data];
        meta[..72].copy_from_slice(&hdr);
        if off_data > 72 {
            fh.read_exact(&mut meta[72..])?;
        }
        let u32_at = |o: usize| u32::from_le_bytes(meta[o..o + 4].try_into().unwrap());
        let u64_at = |o: usize| u64::from_le_bytes(meta[o..o + 8].try_into().unwrap());

        let nslots = hmask + 1;
        let mut hkeys = Vec::with_capacity(nslots);
        let mut hvals = Vec::with_capacity(nslots);
        for i in 0..nslots {
            let o = off_hash + i * 16;
            hkeys.push(u64_at(o));
            hvals.push(u32_at(o + 8));
        }

        let mut fams = Vec::with_capacity(nfams);
        let fam_rec = 20 + (hcap + 1) * 8;
        let mut rankers: Vec<Option<Ranker>> = (0..=16).map(|_| None).collect();
        for f in 0..nfams {
            let o = off_fams + f * fam_rec;
            let cs = u32_at(o) as u64;
            let n_free = u32_at(o + 4) as usize;
            let nl = u32_at(o + 8) as usize;
            let nl_core = u32_at(o + 12) as usize;
            let fm_base = u32_at(o + 16) as usize;
            let mut layer_off = Vec::with_capacity(hcap + 1);
            for h in 0..=hcap {
                layer_off.push(u64_at(o + 20 + h * 8));
            }
            if rankers[n_free].is_none() {
                rankers[n_free] = Some(Ranker::new(g, n_free));
            }
            fams.push(Gdr1Fam { cs, n_free, nl, nl_core, fm_base, layer_off });
        }

        let off_fm = off_fams + nfams * fam_rec;
        let mut arr_fm = Vec::with_capacity(total_arrs);
        for i in 0..total_arrs {
            arr_fm.push(u64_at(off_fm + i * 8));
        }
        drop(meta);

        let data = if let Some(alloc_fn) = alloc {
            let ptr = alloc_fn(data_bytes)?;
            let slice = unsafe { std::slice::from_raw_parts_mut(ptr, data_bytes) };
            fh.read_exact(slice)?;
            Gdr1Buf::External { ptr: ptr as *const u8, len: data_bytes }
        } else {
            let mut v = vec![0u8; data_bytes];
            fh.read_exact(&mut v)?;
            Gdr1Buf::Heap(v)
        };
        Ok(Gdr1Table { g, smin, smax, all_smin, hcap, hmask, hkeys, hvals, fams, arr_fm, rankers, data })
    }

    /// Exact zero-collision lookup returning `(q_u8, probability)`.
    #[inline(always)]
    pub fn probe(&self, b: u64) -> Option<(u8, f32)> {
        let s = tile_sum(b);
        if s < self.smin || s > self.smax {
            return None;
        }
        let a = b & ge_mask(b, self.g);
        let mut p = (a.wrapping_mul(0x9E3779B97F4A7C15) >> 20) as usize & self.hmask;
        let val = loop {
            let k = unsafe { *self.hkeys.get_unchecked(p) };
            if k == a {
                break unsafe { *self.hvals.get_unchecked(p) };
            }
            if k == u64::MAX {
                return None;
            }
            p = (p + 1) & self.hmask;
        };
        let f = (val >> 20) as usize;
        let l = ((val >> 3) & 0x1FFFF) as usize;
        let inv = (val & 7) as usize;
        let fam = unsafe { self.fams.get_unchecked(f) };
        let stride = if s >= self.all_smin { fam.nl } else { fam.nl_core };
        if l >= stride || s < fam.cs {
            return None;
        }
        let h = ((s - fam.cs) >> 1) as usize;
        if h > self.hcap {
            return None;
        }
        let loff = unsafe { *fam.layer_off.get_unchecked(h) };
        if loff == u64::MAX {
            return None;
        }
        let tb = if inv == 0 { b } else { fsym(b, inv) };
        let fm = unsafe { *self.arr_fm.get_unchecked(fam.fm_base + l) };
        let c = unsafe { _pext_u64(tb, fm) };
        let rk = unsafe { self.rankers.get_unchecked(fam.n_free).as_ref().unwrap_unchecked().rank(h, c) };
        let q = unsafe { *self.data.get_unchecked(loff as usize + rk * stride + l) };
        Some((q, dequantize_prob_u8(q)))
    }
}

#[allow(dead_code)]
fn _keep_blk_ref(_: &Blk) {}

/// Flat L2-resident combinadic ranker arrays matching `kernels/gdr1_device.cuh::Gdr1GpuMeta` bit-for-bit.
/// Clamped to `hcap` so total ranker metadata across all `n_free <= 12` fits in ~1.8 MiB (100% A100 L2-resident).
pub struct Gdr1RankerFlat {
    pub hs_chunk: Vec<u16>,   // [4 * 65536]
    pub idx_chunk: Vec<u32>,  // [4 * 65536]
    pub r_m: Vec<u32>,        // [17]
    pub r_w: Vec<u32>,        // [17 * 4]
    pub r_t_off: Vec<u32>,    // [17 * 4]
    pub r_pre_off: Vec<u32>,  // [17 * 4]
    pub r_t_pool: Vec<u64>,
    pub r_pre_pool: Vec<u64>,
}

impl Gdr1RankerFlat {
    pub fn build(g: usize, hcap: usize) -> Self {
        let top = hv(g - 1);
        let mut hs_chunk = vec![u16::MAX; 4 * 65536];
        let mut idx_chunk = vec![0u32; 4 * 65536];
        let mut cnt_chunk: Vec<Vec<u32>> = Vec::with_capacity(4);
        for clen in 1..=4usize {
            let vm = clen * top;
            let mut cnt = vec![0u32; vm + 1];
            for p in 0..(1usize << (4 * clen)) {
                let mut s = 0usize;
                let mut ok = true;
                for i in 0..clen {
                    let d = (p >> (4 * i)) & 15;
                    if d >= g { ok = false; }
                    s += hv(d.min(g - 1));
                }
                if ok {
                    hs_chunk[(clen - 1) * 65536 + p] = s as u16;
                    idx_chunk[(clen - 1) * 65536 + p] = cnt[s];
                    cnt[s] += 1;
                }
            }
            cnt_chunk.push(cnt);
        }
        let mut r_m = vec![0u32; 17];
        let mut r_w = vec![0u32; 17 * 4];
        let mut r_t_off = vec![0u32; 17 * 4];
        let mut r_pre_off = vec![0u32; 17 * 4];
        let mut r_t_pool = Vec::new();
        let mut r_pre_pool = Vec::new();
        for n in 1..=12usize {
            let m = (n + 3) / 4;
            r_m[n] = m as u32;
            let hlim = (n * top).min(hcap);
            let mut t_loc: Vec<Vec<u64>> = Vec::with_capacity(m);
            for j in 0..m {
                let clen = (n - 4 * j).min(4);
                let vm = clen * top;
                let w = vm + 2;
                r_w[n * 4 + j] = w as u32;
                r_t_off[n * 4 + j] = r_t_pool.len() as u32;
                r_pre_off[n * 4 + j] = r_pre_pool.len() as u32;
                let mut tj = vec![0u64; hlim + 1];
                let mut pj = vec![0u64; (hlim + 1) * w];
                for r in 0..=hlim {
                    let mut acc = 0u64;
                    for v in 0..=vm {
                        pj[r * w + v] = acc;
                        if v <= r {
                            let c = cnt_chunk[clen - 1][v] as u64;
                            acc += c * if j == 0 { (r == v) as u64 } else { t_loc[j - 1][r - v] };
                        }
                    }
                    pj[r * w + vm + 1] = acc;
                    tj[r] = acc;
                }
                r_t_pool.extend_from_slice(&tj);
                if j > 0 {
                    r_pre_pool.extend_from_slice(&pj);
                }
                t_loc.push(tj);
            }
        }
        Gdr1RankerFlat { hs_chunk, idx_chunk, r_m, r_w, r_t_off, r_pre_off, r_t_pool, r_pre_pool }
    }

    pub fn total_bytes(&self) -> usize {
        self.hs_chunk.len() * 2
            + self.idx_chunk.len() * 4
            + (self.r_m.len() + self.r_w.len() + self.r_t_off.len() + self.r_pre_off.len()) * 4
            + (self.r_t_pool.len() + self.r_pre_pool.len()) * 8
    }

    #[inline(always)]
    pub fn rank(&self, n_free: usize, h: usize, c: u64) -> usize {
        let m = self.r_m[n_free] as usize;
        let last_len = ((n_free - 1) & 3) + 1;
        if m == 1 {
            return self.idx_chunk[(last_len - 1) * 65536 + (c as usize & 0xFFFF)] as usize;
        }
        let (mut r, mut k) = (h, 0u64);
        for j in (1..m).rev() {
            let clen = if j == m - 1 { last_len } else { 4 };
            let pj = ((c >> (16 * j)) & 0xFFFF) as usize;
            let vj = self.hs_chunk[(clen - 1) * 65536 + pj] as usize;
            let wj = self.r_w[n_free * 4 + j] as usize;
            let pre_off = self.r_pre_off[n_free * 4 + j] as usize;
            let t_off = self.r_t_off[n_free * 4 + (j - 1)] as usize;
            k += self.r_pre_pool[pre_off + r * wj + vj]
                + self.idx_chunk[(clen - 1) * 65536 + pj] as u64 * self.r_t_pool[t_off + (r - vj)];
            r -= vj;
        }
        (k + self.idx_chunk[3 * 65536 + (c as usize & 0xFFFF)] as u64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flat_ranker_matches_exact_ranker() {
        let g = 7usize;
        let hcap = 96usize;
        let flat = Gdr1RankerFlat::build(g, hcap);
        assert!(flat.total_bytes() < 3 * 1024 * 1024, "L2-resident ranker should be < 3 MiB, got {} B", flat.total_bytes());
        for &n_free in &[6usize, 7, 8, 9, 10] {
            let rk = Ranker::new(g, n_free);
            // Spot-check random valid contents across layers h <= hcap
            let mut rng = 0x1234_5678_9ABC_DEF0u64;
            for _ in 0..2000 {
                let mut c = 0u64;
                let mut h = 0usize;
                for i in 0..n_free {
                    rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    let e = ((rng >> 56) as usize) % g;
                    let dh = hv(e);
                    if h + dh <= hcap {
                        c |= (e as u64) << (4 * i);
                        h += dh;
                    }
                }
                assert_eq!(flat.rank(n_free, h, c), rk.rank(h, c));
            }
        }
    }

    #[test]
    fn test_zlayerz_in_memory_cnt_roundtrip() {
        let dir = "/tmp/alfayn48_zlayerz_unit_test";
        let _ = std::fs::remove_dir_all(dir);
        std::fs::create_dir_all(dir).unwrap();
        let n = 200_000usize;
        let mut mk = vec![0u8; n];
        let mut rng = 0xCAFE_BABE_1234_5678u64;
        for i in 0..n {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            if (rng >> 62) != 0 {
                mk[i] = ((rng >> 56) as u8 & 0xF).max(1);
            }
        }
        let t_wr = std::time::Instant::now();
        let nz = crate::blkl::write_sparse_z(dir, 7, &mk);
        let wr_ms = t_wr.elapsed().as_secs_f64() * 1e3;
        assert!(nz > 100_000);
        let zl = crate::blkl::ZLayerZ::open(dir, 7).expect("open ZLayerZ");
        let t_rd = std::time::Instant::now();
        for i in 0..n {
            assert_eq!(zl.read(i), mk[i], "ZLayerZ mismatch at i={i}");
        }
        let rd_ns = t_rd.elapsed().as_secs_f64() * 1e9 / (n as f64);
        println!("ZLayerZ bench (n={n}, nz={nz}): write_sparse_z={wr_ms:.2} ms ({:.1} Mstates/s), ZLayerZ::read={rd_ns:.1} ns/lookup (0 cnt syscalls!)", (n as f64) / (wr_ms * 1e3));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn test_gdr1_multitier_builder_roundtrip() {
        // Build a tiny 2-arrangement G=5 Uni (1 core + 1 non-core in the same family!) and verify
        // Multi-Tier GDR1TB02 across BOTH s < all_smin (core only) and s >= all_smin (all arrs)!
        let g = 5usize; // chain tiles >= 32 (exp >= 5)
        // Two 12-tile chains (4 free cells) with chain sum C = 32768 - 32*... wait: use 12 chain tiles?
        // Simpler: two 10-tile chains (6 free cells): 14,13,12,11,10,9,8,7,6,5 placed differently!
        let a_core: u64 = (14u64 << 0) | (13u64 << 4) | (12u64 << 8) | (11u64 << 12)
                        | (10u64 << 16) | (9u64 << 20) | (8u64 << 24) | (7u64 << 28)
                        | (6u64 << 32) | (5u64 << 36);
        let a_tail: u64 = (14u64 << 0) | (13u64 << 4) | (12u64 << 8) | (11u64 << 12)
                        | (10u64 << 16) | (9u64 << 20) | (8u64 << 24) | (7u64 << 28)
                        | (6u64 << 32) | (5u64 << 40); // tile 5 shifted by 1 cell -> same family!
        let pairs = vec![(0usize, a_core), (0usize, a_tail)];
        let t = Uni::new_multi(&[(0, g)], &[16], 15, &pairs);
        assert_eq!(t.fams.len(), 1);
        assert_eq!(t.fams[0].nl, 2);
        let cs = t.fams[0].cs;
        let smin = cs + 4;       // h = 2
        let all_smin = cs + 8;   // h = 4
        let smax = cs + 10;      // h = 5
        let core_canon = crate::blkl::Lab::canon_arr(a_core);
        let core_flags = vec![t.fams[0].arr.iter().map(|&x| crate::blkl::Lab::canon_arr(x) == core_canon).collect::<Vec<bool>>()];
        assert_eq!(core_flags[0].iter().filter(|&&b| b).count(), 1);

        let path = "/tmp/alfayn48_gdr1_multitier_unit.gdr1";
        let mut bld = Gdr1Builder::new(path.to_string(), &t, smin, smax, all_smin, false, &core_flags);
        let fam = &t.fams[0];
        let mut expected: Vec<(u64, Option<u8>)> = Vec::new();
        for s in (smin..=smax).step_by(2) {
            let h = t.layer(0, s).unwrap();
            let nlen = fam.x.len(h);
            let mut v0 = vec![0f32; nlen * fam.nl];
            for p in 0..nlen {
                let c = fam.x.unrank(h, p);
                for l in 0..fam.nl {
                    let val = (((p * 17 + l * 53 + h * 7) % 1000) as f32) / 1000.0;
                    v0[p * fam.nl + l] = val;
                    if p < 25 {
                        let b = unsafe { std::arch::x86_64::_pdep_u64(c, fam.x.fm[l]) } | fam.arr[l];
                        let is_core = core_flags[0][l];
                        let exp_q = if s >= all_smin || is_core { Some(quantize_prob_u8(val)) } else { None };
                        // Test across all 8 D4 symmetries!
                        for sym in 0..8 {
                            expected.push((fsym(b, sym), exp_q));
                        }
                    }
                }
            }
            bld.write_layer(0, h, fam.nl, nlen, &v0);
        }
        bld.save(&t).unwrap();

        let gt = Gdr1Table::open(path).unwrap();
        let (mut hits, mut misses) = (0usize, 0usize);
        for (b, exp_q) in expected {
            let got = gt.probe(b).map(|(q, _)| q);
            assert_eq!(got, exp_q, "Multi-Tier GDR1 mismatch on board {b:016x}");
            if got.is_some() { hits += 1; } else { misses += 1; }
        }
        assert!(hits > 200 && misses > 100, "Expected both tier hits ({hits}) and non-core low-sum misses ({misses})");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn test_unrank_cursor_bit_exact_and_speedup() {
        // Test G=6, n_free=10 (3 chunks, m=3) on a real layer h=24 (~160k contents):
        let blk = Blk::new(4, 6, 6, Some(vec![0x003F]), false);
        let h = 24usize;
        let len = blk.len(h);
        assert!(len > 50_000);
        let t0 = std::time::Instant::now();
        let mut s_ref = 0u64;
        for p in 0..len {
            s_ref = s_ref.wrapping_add(blk.unrank(h, p));
        }
        let dt_ref = t0.elapsed().as_secs_f64();

        let t1 = std::time::Instant::now();
        let mut cur = blk.unrank_cursor(h, 0);
        let mut s_cur = 0u64;
        for p in 0..len {
            let c = cur.next_content();
            if p < 5000 || p + 5000 >= len {
                assert_eq!(c, blk.unrank(h, p), "UnrankCursor mismatch at p={p}");
            }
            s_cur = s_cur.wrapping_add(c);
        }
        let dt_cur = t1.elapsed().as_secs_f64();
        assert_eq!(s_ref, s_cur, "UnrankCursor sum mismatch");
        println!(
            "UnrankCursor bench (G=6, n=10, h={h}, len={len}): Blk::unrank={:.2} ms ({:.1} ns/st) -> UnrankCursor={:.2} ms ({:.1} ns/st) = {:.2}x FASTER!",
            dt_ref * 1e3, dt_ref * 1e9 / len as f64,
            dt_cur * 1e3, dt_cur * 1e9 / len as f64,
            dt_ref / dt_cur
        );
    }

    #[test]
    fn test_exit_ht_o1_speedup_and_exactness() {
        let n = 500_000usize;
        let mut keys: Vec<u64> = (0..n)
            .map(|i| {
                let mut x = (i as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15);
                x ^= x >> 30;
                x = x.wrapping_mul(0xBF58476D1CE4E5B9);
                x ^ (x >> 27)
            })
            .collect();
        keys.sort_unstable();
        keys.dedup();
        let vals: Vec<f32> = (0..keys.len()).map(|i| (i as f32) * 1e-6).collect();
        let cap = (keys.len() * 2).next_power_of_two();
        let mask = cap - 1;
        let t_build = std::time::Instant::now();
        let mut ht = vec![(u64::MAX, 0.0f32); cap];
        for (&k, &v) in keys.iter().zip(&vals) {
            let mut h = (k ^ (k >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            h ^= h >> 27;
            let mut p = (h as usize) & mask;
            loop {
                if ht[p].0 == u64::MAX || ht[p].0 == k {
                    ht[p] = (k, v);
                    break;
                }
                p = (p + 1) & mask;
            }
        }
        let dt_build = t_build.elapsed().as_secs_f64();

        // Random probe benchmark: binary_search vs O(1) open-addressed hash table
        let nq = 200_000usize;
        let qidx: Vec<usize> = (0..nq).map(|i| (i.wrapping_mul(193939) + 17) % keys.len()).collect();
        let t0 = std::time::Instant::now();
        let mut sum_bs = 0.0f64;
        for &qi in &qidx {
            let k = keys[qi];
            let pos = keys.binary_search(&k).unwrap();
            sum_bs += vals[pos] as f64;
        }
        let dt_bs = t0.elapsed().as_secs_f64();

        let t1 = std::time::Instant::now();
        let mut sum_ht = 0.0f64;
        for &qi in &qidx {
            let k = keys[qi];
            let mut h = (k ^ (k >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            h ^= h >> 27;
            let mut p = (h as usize) & mask;
            let v = unsafe {
                loop {
                    let (kk, vv) = *ht.get_unchecked(p);
                    if kk == k { break vv; }
                    p = (p + 1) & mask;
                }
            };
            assert_eq!(v.to_bits(), vals[qi].to_bits());
            sum_ht += v as f64;
        }
        let dt_ht = t1.elapsed().as_secs_f64();
        assert_eq!(sum_bs.to_bits(), sum_ht.to_bits());
        println!(
            "ExitVal O(1) HT bench (N={}, Q={}, build={:.1} ms): binary_search={:.1} ns/q -> O(1) HT={:.1} ns/q = {:.2}x FASTER!",
            keys.len(), nq, dt_build * 1e3, dt_bs * 1e9 / nq as f64, dt_ht * 1e9 / nq as f64, dt_bs / dt_ht
        );
    }

    #[test]
    #[ignore]
    fn test_exact_topology_landscape_m255() {
        use crate::blku::{canon_arr, Uni};
        let pack = |cells: [u8; 16]| -> u64 {
            let mut b = 0u64;
            for i in 0..16 {
                b |= (cells[i] as u64) << (4 * i);
            }
            b
        };
        // 10 classic m=255 (16K,8K,4K,2K,1K,512,256,128) formations (8 giant tiles, 8 free cells)
        let topos: Vec<(&str, [u8; 16])> = vec![
            ("DPDF (2x4 parallel)",     [14,13,12,11, 10, 9, 8, 7,  0,0,0,0, 0,0,0,0]),
            ("Snake (2x4 winding)",     [14,13,12,11,  7, 8, 9,10,  0,0,0,0, 0,0,0,0]),
            ("4-4-2 (2x4 inv-tail)",    [14,13,12,11, 10, 9, 7, 8,  0,0,0,0, 0,0,0,0]),
            ("2x4-SwapMid",             [14,13,12,11,  9,10, 8, 7,  0,0,0,0, 0,0,0,0]),
            ("LL-332 (3x3 corner)",     [14,13,12, 0, 11,10, 9, 0,  8,7,0,0, 0,0,0,0]),
            ("L3-Snake (3x3 wind)",     [14,13,12, 0,  9,10,11, 0,  8,7,0,0, 0,0,0,0]),
            ("L3-Step (3x3 alt)",       [14,13,12, 0, 11,10, 8, 0,  9,7,0,0, 0,0,0,0]),
            ("3x3-Hollow",              [14,13,12, 0, 11, 0, 9, 0, 10,8,7,0, 0,0,0,0]),
            ("T-Formation",             [14,13,12,11,  0,10, 9, 0,  0,8,7,0, 0,0,0,0]),
            ("Split-Edge (4+2+2)",      [14,13,12,11, 10, 0, 0, 9,  8,0,0,7, 0,0,0,0]),
        ];
        println!("\n=== EXACT FIXED-WALL (1-arr, G=7, hcap=96, S<=32832) m=255 TOPOLOGY LANDSCAPE ===");
        println!("{:<24} | {:>12} | {:>12} | {:>10}", "Topology", "P(make 128)", "P(32K exact)", "Cascade Gap");
        println!("{}", "-".repeat(68));
        for (name, grid) in topos {
            let arr = canon_arr(pack(grid));
            // 1. Idealized dup=7: probability of creating ANY second 128 inside the 8 free cells (fixed wall)
            let mut u_dup = Uni::new(7, 15, 96, &[arr]);
            u_dup.scap = 32832;
            u_dup.dup = 7;
            let mut v1: Vec<Vec<f32>> = vec![Vec::new(); u_dup.fams.len()];
            let mut v2: Vec<Vec<f32>> = vec![Vec::new(); u_dup.fams.len()];
            let mut s = 32832u64;
            let mut p_dup = 0.0f32;
            while s >= 32640 {
                let mut a = vec![Vec::new(); u_dup.fams.len()];
                for f in 0..u_dup.fams.len() {
                    if let Some(h) = u_dup.layer(f, s) {
                        a[f] = u_dup.pass_a(f, h, &v1[f], &v2[f]);
                    }
                }
                if s == 32640 { p_dup = a[0][0]; break; }
                v2 = v1;
                v1 = vec![Vec::new(); u_dup.fams.len()];
                for f in 0..u_dup.fams.len() {
                    if let Some(h) = u_dup.layer(f, s) {
                        v1[f] = u_dup.pass_v(f, h, s, &a, None).0;
                    }
                }
                s -= 2;
            }

            // 2. Exact fixed-wall P(merge 128+128 -> 256): add ONLY the <=8 direct +128 (k=9, n=7, <1 MB RAM!)
            // placements on free cells of `arr`, with dup=8 (wins iff 128+128 actually merges to 256+256!).
            let mut arrs = vec![arr];
            for c in 0..16 {
                if ((arr >> (4 * c)) & 15) == 0 {
                    arrs.push(canon_arr(arr | (7u64 << (4 * c))));
                }
            }
            arrs.sort_unstable();
            arrs.dedup();
            let mut u_ex = Uni::new(7, 15, 96, &arrs);
            u_ex.scap = 32832;
            u_ex.dup = 8;
            let mut e1: Vec<Vec<f32>> = vec![Vec::new(); u_ex.fams.len()];
            let mut e2: Vec<Vec<f32>> = vec![Vec::new(); u_ex.fams.len()];
            let mut s = 32832u64;
            let mut p_ex = 0.0f32;
            while s >= 32640 {
                let mut a = vec![Vec::new(); u_ex.fams.len()];
                for f in 0..u_ex.fams.len() {
                    if let Some(h) = u_ex.layer(f, s) {
                        a[f] = u_ex.pass_a(f, h, &e1[f], &e2[f]);
                    }
                }
                if s == 32640 {
                    for f in 0..u_ex.fams.len() {
                        if u_ex.fams[f].cs == 32640 {
                            p_ex = a[f][0];
                        }
                    }
                    break;
                }
                e2 = e1;
                e1 = vec![Vec::new(); u_ex.fams.len()];
                for f in 0..u_ex.fams.len() {
                    if let Some(h) = u_ex.layer(f, s) {
                        e1[f] = u_ex.pass_v(f, h, s, &a, None).0;
                    }
                }
                s -= 2;
            }
            println!(
                "{:<24} | {:>11.3}% | {:>11.3}% | {:>+9.3}% (arrs={})",
                name,
                p_dup * 100.0,
                p_ex * 100.0,
                (p_ex - p_dup) * 100.0,
                u_ex.fams.iter().map(|f| f.nl).sum::<usize>()
            );
        }
    }

    #[test]
    #[ignore]
    fn test_gdr_rate_distortion_real_dp() {
        use crate::blku::{canon_arr, Uni};
        // Solve exact G=7 DPDF (m=255, 3.65M real exact states across h=0..80, <2 MB RAM)
        let mut arr = 0u64;
        for (i, &e) in [14u8,13,12,11, 10,9,8,7, 0,0,0,0, 0,0,0,0].iter().enumerate() {
            arr |= (e as u64) << (4 * i);
        }
        let arr = canon_arr(arr);
        let mut u = Uni::new(7, 15, 80, &[arr]);
        u.scap = 32800;
        u.dup = 7;
        let mut v1: Vec<Vec<f32>> = vec![Vec::new(); 1];
        let mut v2: Vec<Vec<f32>> = vec![Vec::new(); 1];

        let mut hist_q8 = [0u64; 256];
        let mut hist_delta = [0u64; 512];
        let mut total_n = 0u64;
        let mut se_q8 = 0.0f64;
        let mut se_q6 = 0.0f64;
        let mut se_q4b = 0.0f64;
        let mut max_q8 = 0.0f64;
        let mut max_q6 = 0.0f64;
        let mut max_q4b = 0.0f64;

        let q8_enc = |p: f32| -> u8 {
            if p <= 0.0 { 0 } else if p >= 1.0 { 255 }
            else { ((1.0 - (1.0 - p).sqrt()) * 255.0 + 0.5).clamp(1.0, 254.0) as u8 }
        };
        let q8_dec = |q: u8| -> f32 {
            if q == 0 { 0.0 } else if q == 255 { 1.0 }
            else { let d = (255.0 - q as f32) / 255.0; 1.0 - d * d }
        };
        let q6_dec = |p: f32| -> f32 {
            let q = if p <= 0.0 { 0 } else if p >= 1.0 { 63 }
            else { ((1.0 - (1.0 - p).sqrt()) * 63.0 + 0.5).clamp(1.0, 62.0) as u8 };
            if q == 0 { 0.0 } else if q == 63 { 1.0 }
            else { let d = (63.0 - q as f32) / 63.0; 1.0 - d * d }
        };

        let mut s = 32800u64;
        while s >= 32640 {
            let a = vec![u.pass_a(0, u.layer(0, s).unwrap(), &v1[0], &v2[0])];
            v2 = v1;
            v1 = vec![u.pass_v(0, u.layer(0, s).unwrap(), s, &a, None).0];
            let layer = &v1[0];
            let mut prev_q = 0i32;
            for chunk in layer.chunks(32) {
                let mut qmin = 255u8;
                let mut qmax = 0u8;
                let mut qs = [0u8; 32];
                for (i, &p) in chunk.iter().enumerate() {
                    let q = q8_enc(p);
                    qs[i] = q;
                    if q < qmin { qmin = q; }
                    if q > qmax { qmax = q; }
                    hist_q8[q as usize] += 1;
                    let d = (q as i32 - prev_q + 255).clamp(0, 511) as usize;
                    hist_delta[d] += 1;
                    prev_q = q as i32;
                }
                let span = (qmax - qmin) as f32;
                for (i, &p) in chunk.iter().enumerate() {
                    let p8 = q8_dec(qs[i]);
                    let p6 = q6_dec(p);
                    let nib = if span == 0.0 { 0u8 } else { (((qs[i] - qmin) as f32 * 15.0 / span) + 0.5).clamp(0.0, 15.0) as u8 };
                    let q4_rec = (qmin as f32 + (nib as f32) * span / 15.0 + 0.5).clamp(0.0, 255.0) as u8;
                    let p4b = q8_dec(q4_rec);
                    let e8 = (p as f64 - p8 as f64).abs();
                    let e6 = (p as f64 - p6 as f64).abs();
                    let e4 = (p as f64 - p4b as f64).abs();
                    se_q8 += e8 * e8; se_q6 += e6 * e6; se_q4b += e4 * e4;
                    if e8 > max_q8 { max_q8 = e8; }
                    if e6 > max_q6 { max_q6 = e6; }
                    if e4 > max_q4b { max_q4b = e4; }
                    total_n += 1;
                }
            }
            if s == 32640 { break; }
            s -= 2;
        }
        let entropy = |h: &[u64]| -> f64 {
            let t = total_n as f64;
            h.iter().filter(|&&c| c > 0).map(|&c| { let p = c as f64 / t; -p * p.log2() }).sum()
        };
        let h_raw = entropy(&hist_q8);
        let h_del = entropy(&hist_delta);
        println!("\n=== EXACT RATE-DISTORTION ON {total_n} REAL G=7 RETROGRADE STATES ===");
        println!("  Shannon Entropy H(q8)        = {:.3} bits/state ({:.3} B/state)", h_raw, h_raw / 8.0);
        println!("  Delta Entropy   H(dq8)       = {:.3} bits/state ({:.3} B/state, {:.2}x vs 8b)", h_del, h_del / 8.0, 8.0 / h_del);
        println!("  GDR1 (8-bit,   1.0000 B/st)  : RMSE = {:.5}, MaxErr = {:.5} (16.0x vs VHT2)", (se_q8 / total_n as f64).sqrt(), max_q8);
        println!("  GDR-Q6 (6-bit, 0.7500 B/st)  : RMSE = {:.5}, MaxErr = {:.5} (21.3x vs VHT2)", (se_q6 / total_n as f64).sqrt(), max_q6);
        println!("  GDR-Q4B32 (    0.5625 B/st)  : RMSE = {:.5}, MaxErr = {:.5} (28.4x vs VHT2)", (se_q4b / total_n as f64).sqrt(), max_q4b);
    }

    #[test]
    #[ignore]
    fn test_1step_dynamic_slide_gain_m255() {
        use crate::blku::{canon_arr, Uni};
        let pack = |cells: [u8; 16]| -> u64 {
            let mut b = 0u64;
            for i in 0..16 { b |= (cells[i] as u64) << (4 * i); }
            b
        };
        let bt = crate::board::Tables::new();
        let topos: Vec<(&str, [u8; 16])> = vec![
            ("DPDF (2x4 parallel)",  [14,13,12,11, 10, 9, 8, 7, 0,0,0,0, 0,0,0,0]),
            ("Snake (2x4 winding)",  [14,13,12,11,  7, 8, 9,10, 0,0,0,0, 0,0,0,0]),
            ("4-4-2 (inv-tail)",     [14,13,12,11, 10, 9, 7, 8, 0,0,0,0, 0,0,0,0]),
            ("LL-332 (3x3 corner)",  [14,13,12, 0, 11,10, 9, 0, 8,7,0,0, 0,0,0,0]),
        ];
        println!("\n=== 1-STEP & 2-STEP PURE SLIDE CLOSURE (k=8 ONLY, n=8, <10 MB RAM, dup=7, hcap=88) ===");
        for (name, grid) in topos {
            let root = canon_arr(pack(grid));
            // BFS 2 steps of pure slides of the 8 chain tiles (with optional 1-cell blocker in 1..4 positions? Just pure slides + single-row slides!)
            let mut arrs: std::collections::HashSet<u64> = std::collections::HashSet::new();
            arrs.insert(root);
            // Generate all 1-move and 2-move slide images of the 8 chain tiles (assuming arbitrary free-cell blockers via single-tile shifts along each dir)
            for _step in 0..2 {
                let cur: Vec<u64> = arrs.iter().copied().collect();
                for a in cur {
                    for d in 0..4 {
                        let (nb, _) = bt.mv(a, d);
                        if nb != a {
                            arrs.insert(canon_arr(nb));
                        }
                    }
                    // Also test sliding with 1 free cell occupied by a low blocker (simulates partial-row slide!)
                    for c in 0..16 {
                        if ((a >> (4 * c)) & 15) != 0 { continue; }
                        let with_blk = a | (1u64 << (4 * c));
                        for d in 0..4 {
                            let (nb, _) = bt.mv(with_blk, d);
                            // Strip the blocker (exp 1)
                            let mut clean = 0u64;
                            let mut k = 0;
                            for i in 0..16 {
                                let e = (nb >> (4 * i)) & 15;
                                if e >= 7 { clean |= e << (4 * i); k += 1; }
                            }
                            if k == 8 && arrs.len() < 32 {
                                arrs.insert(canon_arr(clean));
                            }
                        }
                    }
                }
            }
            let mut list: Vec<u64> = arrs.into_iter().collect();
            list.sort_unstable();
            let root_idx = list.iter().position(|&x| x == root).unwrap();
            let mut u = Uni::new(7, 15, 88, &list);
            u.scap = 32816;
            u.dup = 7;
            let mut v1: Vec<Vec<f32>> = vec![Vec::new(); u.fams.len()];
            let mut v2: Vec<Vec<f32>> = vec![Vec::new(); u.fams.len()];
            let mut s = 32816u64;
            let mut p_root = 0.0f32;
            while s >= 32640 {
                let a: Vec<Vec<f32>> = (0..u.fams.len()).map(|f| {
                    if let Some(h) = u.layer(f, s) { u.pass_a(f, h, &v1[f], &v2[f]) } else { Vec::new() }
                }).collect();
                if s == 32640 {
                    // Locate root inside family 0
                    let fi = u.fams[0].arr.iter().position(|&x| x == root).unwrap();
                    p_root = a[0][fi];
                    break;
                }
                v2 = v1;
                v1 = (0..u.fams.len()).map(|f| {
                    if let Some(h) = u.layer(f, s) { u.pass_v(f, h, s, &a, None).0 } else { Vec::new() }
                }).collect();
                s -= 2;
            }
            let _ = root_idx;
            println!("  {:<22} | {:2} slide-arrs | P(make 128) = {:.3}%", name, list.len(), p_root * 100.0);
        }
    }

    #[test]
    #[ignore]
    fn test_exact_policy_entropy_and_regret_g7() {
        use crate::blku::{canon_arr, Uni};
        // Exact DPDF 2x4 m=255 retrograde DP (3.65M states, < 15 MB RAM, < 0.5s):
        // Measures exact optimal move-set cardinality, 4-bit policy mask Shannon entropy H(M*),
        // and runner-up blunder cliff distribution Delta P = V*(s) - Q*(s, a_2nd).
        let grid: [u8; 16] = [14,13,12,11, 10,9,8,7, 0,0,0,0, 0,0,0,0];
        let mut arr = 0u64;
        for i in 0..16 { arr |= (grid[i] as u64) << (4 * i); }
        let arr = canon_arr(arr);
        let mut u = Uni::new(7, 15, 96, &[arr]);
        u.scap = 32832;
        u.dup = 7;

        let mut v1: Vec<Vec<f32>> = vec![Vec::new(); u.fams.len()];
        let mut v2: Vec<Vec<f32>> = vec![Vec::new(); u.fams.len()];

        let mut mask_hist = [0u64; 16]; // 4-bit mask (eps = 0.0002)
        let mut card_eps = [[0u64; 5]; 4]; // eps = [0.0, 0.0002, 0.001, 0.005], |M*| in 1..4
        let eps_list = [0.0f32, 0.0002, 0.001, 0.005];
        let mut n_live = 0u64;
        let mut n_multi_legal = 0u64;
        let mut sum_regret = 0.0f64;
        let mut cliff_01 = 0u64;
        let mut cliff_05 = 0u64;
        let mut cliff_20 = 0u64;
        let mut cliff_50 = 0u64;
        // Track blunder-cliff rate by free-sum band (h = 2..16, 18..32, 34..48, 50..64, 66..80, 82..96)
        let mut band_n = [0u64; 6];
        let mut band_regret = [0.0f64; 6];
        let mut band_c20 = [0u64; 6];
        let mut band_uniq = [0u64; 6];

        let mut s = 32832u64;
        while s >= 32642 {
            let a: Vec<Vec<f32>> = (0..u.fams.len()).map(|f| {
                if let Some(h) = u.layer(f, s) { u.pass_a(f, h, &v1[f], &v2[f]) } else { Vec::new() }
            }).collect();
            let h = u.layer(0, s).unwrap();
            let len = u.fams[0].x.len(h);
            let mut cur = u.fams[0].x.unrank_cursor(h, 0);
            let bi = ((h.saturating_sub(1)) / 16).min(5);
            for _ in 0..len {
                let c = cur.next_content();
                let qs = u.moves(s, &a, 0, 0, c);
                let mut best = -1.0f32;
                let mut second = -1.0f32;
                let mut n_leg = 0usize;
                for d in 0..4 {
                    if qs[d] >= 0.0 {
                        n_leg += 1;
                        if qs[d] > best { second = best; best = qs[d]; }
                        else if qs[d] > second { second = qs[d]; }
                    }
                }
                if best > 0.0 {
                    n_live += 1;
                    let mut m02 = 0u8;
                    for (ei, &ep) in eps_list.iter().enumerate() {
                        let mut cnt = 0usize;
                        for d in 0..4 {
                            if qs[d] >= 0.0 && qs[d] >= best - ep {
                                cnt += 1;
                                if ei == 1 { m02 |= 1u8 << d; }
                            }
                        }
                        card_eps[ei][cnt] += 1;
                    }
                    mask_hist[m02 as usize] += 1;
                    if n_leg >= 2 {
                        n_multi_legal += 1;
                        let dp = (best - second).max(0.0);
                        sum_regret += dp as f64;
                        if dp > 0.01 { cliff_01 += 1; }
                        if dp > 0.05 { cliff_05 += 1; }
                        if dp > 0.20 { cliff_20 += 1; band_c20[bi] += 1; }
                        if dp > 0.50 { cliff_50 += 1; }
                        band_n[bi] += 1;
                        band_regret[bi] += dp as f64;
                        if dp > 0.0002 { band_uniq[bi] += 1; }
                    }
                }
            }
            v2 = v1;
            v1 = (0..u.fams.len()).map(|f| {
                if let Some(h) = u.layer(f, s) { u.pass_v(f, h, s, &a, None).0 } else { Vec::new() }
            }).collect();
            s -= 2;
        }
        let mut h_mask = 0.0f64;
        for &cnt in &mask_hist {
            if cnt > 0 {
                let p = cnt as f64 / n_live as f64;
                h_mask -= p * p.log2();
            }
        }
        println!("\n=== EXACT POLICY ENTROPY & BLUNDER-CLIFF ANALYSIS (G=7 DPDF, N_live={} states) ===", n_live);
        println!("4-bit Optimal Mask (eps=0.0002) Shannon Entropy H(M*) = {:.3} bits/state (vs 4.000 raw, {:.2}x lossless potential)",
            h_mask, 4.0 / h_mask);
        for (ei, &ep) in eps_list.iter().enumerate() {
            println!("  eps={:.4}: |M*|=1: {:.2}% | |M*|=2: {:.2}% | |M*|=3: {:.2}% | |M*|=4: {:.2}%",
                ep,
                100.0 * card_eps[ei][1] as f64 / n_live as f64,
                100.0 * card_eps[ei][2] as f64 / n_live as f64,
                100.0 * card_eps[ei][3] as f64 / n_live as f64,
                100.0 * card_eps[ei][4] as f64 / n_live as f64);
        }
        println!("Runner-up Blunder Cost DeltaP = V*(s) - Q*(s, a_2nd) across {} multi-legal live states:", n_multi_legal);
        println!("  Mean DeltaP = {:.4} ({:.2} pp) | >1pp: {:.2}% | >5pp: {:.2}% | >20pp: {:.2}% | >50pp: {:.2}%",
            sum_regret / n_multi_legal as f64,
            100.0 * sum_regret / n_multi_legal as f64,
            100.0 * cliff_01 as f64 / n_multi_legal as f64,
            100.0 * cliff_05 as f64 / n_multi_legal as f64,
            100.0 * cliff_20 as f64 / n_multi_legal as f64,
            100.0 * cliff_50 as f64 / n_multi_legal as f64);
        println!("By free-space tile sum s_free (2*h):");
        let labels = ["2..32", "34..64", "66..96", "98..128", "130..160", "162..192"];
        for bi in 0..6 {
            if band_n[bi] > 0 {
                println!("  s_free={:<8} (n={:>7}): unique_opt={:>5.2}% | mean_DeltaP={:>5.2} pp | cliff(>20pp)={:>5.2}%",
                    labels[bi], band_n[bi],
                    100.0 * band_uniq[bi] as f64 / band_n[bi] as f64,
                    100.0 * band_regret[bi] / band_n[bi] as f64,
                    100.0 * band_c20[bi] as f64 / band_n[bi] as f64);
            }
        }
    }
}
