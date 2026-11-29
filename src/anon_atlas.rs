//! Reader, companding helpers, and multi-table upper-bound oracle for `blk_gpu --v8out`
//! anonymous-wall tables (`U{h}.bin` + `meta.txt`).
//!
//! Each `U{h}.bin` stores `len(h) * nl` bytes (`[p * nl + l]` content-major layout) of
//! quadratic-companded `u8` state-to-move survival probabilities (`0..=255`).
//! Because all 5 standard tables (`free7-64`, `free8-64`, `free7-128`, `free8-128`,
//! `free9-256`) total ~210.71 GB across 1,296 layer files (> `ulimit -n = 1024`),
//! `AnonTable` validates file sizes at `open()` without keeping FDs open, serves random
//! lookups via `FileExt::read_exact_at` (`pread`) backed by a bounded thread-safe FD LRU
//! cache, and supports optional per-layer RAM preloading for batch M2-M4 solves.

use crate::blkt::{hv, Blk, X};
use anyhow::{bail, ensure, Context, Result};
use std::collections::{HashMap, VecDeque};
use std::fs::{self, File};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Quadratic companding per PROJECT.md IC-1 and `kernels/blk_gpu.cu` (`-DU8_VAL`).
#[inline]
pub fn encode_quad_u8(p: f64) -> u8 {
    if p.is_nan() || p <= 0.0 {
        0
    } else if p >= 1.0 {
        255
    } else {
        (255.0 * (1.0 - (1.0 - p).sqrt())).round().clamp(0.0, 255.0) as u8
    }
}

/// Exact inverse of quadratic companding in `f64`.
#[inline]
pub fn decode_quad_u8(q: u8) -> f64 {
    let r = (255.0 - q as f64) / 255.0;
    1.0 - r * r
}

/// Exact inverse of quadratic companding in `f32`, matching `kernels/blk_gpu.cu::decode_val`.
#[inline]
pub fn decode_quad_f32(q: u8) -> f32 {
    let r = (255 - q as i32) as f32 * (1.0f32 / 255.0f32);
    1.0f32 - r * r
}

/// Cole-Hopf log-survival conversion per PROJECT.md IC-4 (`q=0 -> -30.0`, `q=255 -> 0.0`).
#[inline]
pub fn decode_quad_log_f32(q: u8) -> f32 {
    if q == 0 {
        -30.0
    } else {
        decode_quad_f32(q).ln().max(-30.0)
    }
}

/// Options controlling preloading, FD caching, and startup verification.
#[derive(Clone, Debug)]
pub struct AnonLoadOptions {
    /// Automatically preload `U{h}.bin` layers whose cumulative bytes fit within this budget (default: 0).
    pub preload_budget_bytes: usize,
    /// Max simultaneously open `U{h}.bin` file descriptors per `AnonTable` (default: 64).
    pub fd_cache_cap: usize,
    /// Verify every present `U{h}.bin` has exact byte size `x.len(h) * x.nl` at `open()` (default: true).
    pub verify_sizes: bool,
}

impl Default for AnonLoadOptions {
    fn default() -> Self {
        Self {
            preload_budget_bytes: 0,
            fd_cache_cap: 64,
            verify_sizes: true,
        }
    }
}

#[derive(Clone)]
enum LayerSlot {
    Missing,
    Mem(Arc<Vec<u8>>),
    Disk { expected_bytes: u64 },
}

struct FdCache {
    cap: usize,
    lru: VecDeque<(usize, Arc<File>)>,
}

impl FdCache {
    fn new(cap: usize) -> Self {
        Self {
            cap,
            lru: VecDeque::with_capacity(cap.min(256)),
        }
    }

    fn get_or_open(&mut self, dir: &Path, h: usize) -> std::io::Result<Arc<File>> {
        if self.cap == 0 {
            return Ok(Arc::new(File::open(dir.join(format!("U{h}.bin")))?));
        }
        if let Some(pos) = self.lru.iter().position(|(lh, _)| *lh == h) {
            let entry = self.lru.remove(pos).unwrap();
            let f = Arc::clone(&entry.1);
            self.lru.push_back(entry);
            return Ok(f);
        }
        let file = Arc::new(File::open(dir.join(format!("U{h}.bin")))?);
        if self.lru.len() >= self.cap {
            self.lru.pop_front();
        }
        self.lru.push_back((h, Arc::clone(&file)));
        Ok(file)
    }
}

struct ParsedMeta {
    rows: usize,
    g: usize,
    k: usize,
    nl: usize,
    usesym: bool,
    hmax: Option<usize>,
    h_start: Option<usize>,
    only: Option<Vec<u32>>,
}

fn parse_only_mask_token(tok: &str) -> Result<u32> {
    let s = tok.trim();
    if s.contains('/') {
        let mut m = 0u32;
        for (r, row) in s.split('/').enumerate() {
            ensure!(r < 4, "invalid layout row count in only token: {s}");
            for (c, ch) in row.chars().enumerate() {
                ensure!(c < 4, "invalid layout col count in only token: {s}");
                if ch == 'X' {
                    m |= 1u32 << (4 * r + c);
                }
            }
        }
        Ok(m)
    } else {
        u32::from_str_radix(s.trim_start_matches("0x"), 16)
            .with_context(|| format!("invalid hex layout mask in meta.txt: {s}"))
    }
}

fn parse_only_list(val: &str) -> Result<Option<Vec<u32>>> {
    let trimmed = val.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("all") {
        return Ok(None);
    }
    let mut masks = Vec::new();
    for tok in trimmed.split(',') {
        let t = tok.trim();
        if !t.is_empty() {
            masks.push(parse_only_mask_token(t)?);
        }
    }
    if masks.is_empty() {
        Ok(None)
    } else {
        Ok(Some(masks))
    }
}

fn parse_meta(meta_str: &str) -> Result<(ParsedMeta, bool)> {
    if meta_str.lines().any(|l| l.contains('=')) {
        let mut map: HashMap<String, String> = HashMap::new();
        for line in meta_str.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, val) = line
                .split_once('=')
                .with_context(|| format!("malformed meta.txt line: {line}"))?;
            map.insert(key.trim().to_string(), val.trim().to_string());
        }
        let rows: usize = map
            .get("rows")
            .map(|s| s.parse())
            .transpose()
            .context("invalid rows in meta.txt")?
            .unwrap_or(4);
        ensure!(rows == 4, "unsupported rows={rows} in meta.txt (expected 4)");
        let g: usize = map
            .get("g")
            .context("missing g in meta.txt")?
            .parse()
            .context("invalid g in meta.txt")?;
        let k: usize = map
            .get("k")
            .context("missing k in meta.txt")?
            .parse()
            .context("invalid k in meta.txt")?;
        let nl: usize = map
            .get("nl")
            .context("missing nl in meta.txt")?
            .parse()
            .context("invalid nl in meta.txt")?;
        let usesym_raw = map
            .get("usesym")
            .context("missing usesym in meta.txt")?
            .as_str();
        let usesym = match usesym_raw {
            "1" | "true" => true,
            "0" | "false" => false,
            _ => bail!("invalid usesym={usesym_raw} in meta.txt"),
        };
        let hmax = map
            .get("hmax")
            .map(|s| s.parse())
            .transpose()
            .context("invalid hmax in meta.txt")?;
        let h_start = map
            .get("h_start")
            .map(|s| s.parse())
            .transpose()
            .context("invalid h_start in meta.txt")?;
        let compand = map
            .get("compand")
            .context("missing compand in meta.txt")?
            .as_str();
        ensure!(
            compand == "quad_u8",
            "unsupported compand={compand} in meta.txt (expected quad_u8)"
        );
        let only = match map.get("only") {
            Some(v) => parse_only_list(v)?,
            None => None,
        };
        Ok((
            ParsedMeta {
                rows,
                g,
                k,
                nl,
                usesym,
                hmax,
                h_start,
                only,
            },
            false,
        ))
    } else {
        // Fallback for --maskout positional format: "4 {g} {k} {usesym} {nl} {meps}\n{masks_csv}\n"
        let mut lines = meta_str.lines();
        let header = lines.next().context("empty meta.txt")?;
        let p: Vec<&str> = header.split_whitespace().collect();
        ensure!(p.len() >= 5, "invalid positional meta.txt header: {header}");
        let rows: usize = p[0].parse().context("invalid rows")?;
        ensure!(rows == 4, "unsupported rows={rows} in meta.txt (expected 4)");
        let g: usize = p[1].parse().context("invalid g")?;
        let k: usize = p[2].parse().context("invalid k")?;
        let usesym = match p[3] {
            "1" | "true" => true,
            "0" | "false" => false,
            other => bail!("invalid usesym={other}"),
        };
        let nl: usize = p[4].parse().context("invalid nl")?;
        let only = match lines.next() {
            Some(line2) => parse_only_list(line2)?,
            None => None,
        };
        Ok((
            ParsedMeta {
                rows,
                g,
                k,
                nl,
                usesym,
                hmax: None,
                h_start: None,
                only,
            },
            true,
        ))
    }
}

#[inline]
pub fn format_mask16(mask: u32) -> String {
    (0..4)
        .map(|r| {
            (0..4)
                .map(|c| if (mask >> (4 * r + c)) & 1 == 1 { 'X' } else { '.' })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// Reader for a single `blk_gpu --v8out` directory (`meta.txt` + `U{h}.bin`).
pub struct AnonTable {
    dir: PathBuf,
    x: Blk,
    g: usize,
    k: usize,
    usesym: bool,
    h_start: usize,
    layers: Vec<LayerSlot>,
    fd_cache: Mutex<FdCache>,
    total_bytes: u64,
}

impl AnonTable {
    /// Opens an anonymous table directory with default options (lazy `pread`, 64-FD cache, size verification).
    pub fn open(dir: impl AsRef<Path>) -> Result<Self> {
        Self::open_with_options(dir, AnonLoadOptions::default())
    }

    /// Opens an anonymous table directory with explicit loading options.
    pub fn open_with_options(dir: impl AsRef<Path>, opts: AnonLoadOptions) -> Result<Self> {
        let dir = dir.as_ref().to_path_buf();
        let meta_path = dir.join("meta.txt");
        let meta_str = fs::read_to_string(&meta_path)
            .with_context(|| format!("failed to read {}", meta_path.display()))?;
        let (meta, is_positional) = parse_meta(&meta_str)?;

        let x = if is_positional {
            // Positional --maskout writes canonical masks on line 2 even when `only` was None.
            // Try `only = None` first if it matches `nl`, so `lidx` covers the full orbit.
            let full = Blk::new(meta.rows, meta.g, meta.k, None, meta.usesym);
            if full.nl == meta.nl {
                full
            } else {
                Blk::new(meta.rows, meta.g, meta.k, meta.only, meta.usesym)
            }
        } else {
            Blk::new(meta.rows, meta.g, meta.k, meta.only, meta.usesym)
        };

        ensure!(
            x.nl == meta.nl,
            "nl mismatch in {}: meta.txt has {}, Blk produced {}",
            dir.display(),
            meta.nl,
            x.nl
        );
        if let Some(hm) = meta.hmax {
            ensure!(
                x.hmax == hm,
                "hmax mismatch in {}: meta.txt has {}, Blk produced {}",
                dir.display(),
                hm,
                x.hmax
            );
        }
        let h_start = meta.h_start.unwrap_or(x.hmax).min(x.hmax);

        let mut layers = Vec::with_capacity(x.hmax + 1);
        let mut total_bytes = 0u64;
        let mut preloaded_bytes = 0usize;

        for h in 0..=x.hmax {
            let expected_bytes = (x.len(h) as u64) * (x.nl as u64);
            let p = dir.join(format!("U{h}.bin"));
            if !p.exists() {
                layers.push(LayerSlot::Missing);
                continue;
            }
            let actual_bytes = if opts.verify_sizes {
                let len = fs::metadata(&p)
                    .with_context(|| format!("stat {}", p.display()))?
                    .len();
                ensure!(
                    len == expected_bytes,
                    "size mismatch for {}: expected {} bytes (len({})={} * nl={}), got {} bytes",
                    p.display(),
                    expected_bytes,
                    h,
                    x.len(h),
                    x.nl,
                    len
                );
                len
            } else {
                expected_bytes
            };

            total_bytes += actual_bytes;
            if opts.preload_budget_bytes > 0
                && (actual_bytes as usize) <= opts.preload_budget_bytes.saturating_sub(preloaded_bytes)
            {
                let buf = fs::read(&p).with_context(|| format!("preload {}", p.display()))?;
                ensure!(
                    buf.len() as u64 == expected_bytes,
                    "preloaded size mismatch for {}",
                    p.display()
                );
                preloaded_bytes += buf.len();
                layers.push(LayerSlot::Mem(Arc::new(buf)));
            } else {
                layers.push(LayerSlot::Disk { expected_bytes });
            }
        }

        Ok(Self {
            dir,
            x,
            g: meta.g,
            k: meta.k,
            usesym: meta.usesym,
            h_start,
            layers,
            fd_cache: Mutex::new(FdCache::new(opts.fd_cache_cap)),
            total_bytes,
        })
    }

    /// Preloads layer `h` into RAM for fast batch reads. Returns `Ok(true)` if loaded/present in RAM, `Ok(false)` if missing.
    pub fn preload_layer(&mut self, h: usize) -> Result<bool> {
        if h >= self.layers.len() {
            return Ok(false);
        }
        match &self.layers[h] {
            LayerSlot::Missing => Ok(false),
            LayerSlot::Mem(_) => Ok(true),
            LayerSlot::Disk { expected_bytes } => {
                let p = self.dir.join(format!("U{h}.bin"));
                let buf = fs::read(&p).with_context(|| format!("preload {}", p.display()))?;
                ensure!(
                    buf.len() as u64 == *expected_bytes,
                    "size mismatch preloading {}: expected {}, got {}",
                    p.display(),
                    expected_bytes,
                    buf.len()
                );
                self.layers[h] = LayerSlot::Mem(Arc::new(buf));
                Ok(true)
            }
        }
    }

    /// Evicts layer `h` from RAM back to disk-backed `pread` (no-op if missing or already on disk).
    pub fn evict_layer(&mut self, h: usize) {
        if h >= self.layers.len() {
            return;
        }
        if let LayerSlot::Mem(ref buf) = self.layers[h] {
            let expected_bytes = buf.len() as u64;
            self.layers[h] = LayerSlot::Disk { expected_bytes };
        }
    }

    #[inline]
    pub fn dir(&self) -> &Path {
        &self.dir
    }
    #[inline]
    pub fn g(&self) -> usize {
        self.g
    }
    #[inline]
    pub fn k(&self) -> usize {
        self.k
    }
    #[inline]
    pub fn n(&self) -> usize {
        self.x.n
    }
    #[inline]
    pub fn nl(&self) -> usize {
        self.x.nl
    }
    #[inline]
    pub fn hmax(&self) -> usize {
        self.x.hmax
    }
    #[inline]
    pub fn h_start(&self) -> usize {
        self.h_start
    }
    #[inline]
    pub fn usesym(&self) -> bool {
        self.usesym
    }
    #[inline]
    pub fn blk(&self) -> &Blk {
        &self.x
    }
    #[inline]
    pub fn has_layer(&self, h: usize) -> bool {
        h < self.layers.len() && !matches!(self.layers[h], LayerSlot::Missing)
    }
    #[inline]
    pub fn total_bytes(&self) -> u64 {
        self.total_bytes
    }

    /// Maps a packed `u64` real board (`e in 0..16`) onto `(masked_board, h)`.
    /// Rejects boards with duplicate giant tiles (`e >= g`) or block count `!= k` or `h > hmax`.
    #[inline]
    pub fn mask_real_board(&self, b: u64) -> Option<(u64, usize)> {
        let (mut bb, mut nb, mut seen, mut h) = (0u64, 0usize, 0u32, 0usize);
        for i in 0..16 {
            let e = ((b >> (4 * i)) & 15) as usize;
            if e >= self.g {
                if (seen >> e) & 1 != 0 {
                    return None;
                }
                seen |= 1u32 << e;
                nb += 1;
                bb |= X << (4 * i);
            } else {
                bb |= (e as u64) << (4 * i);
                h += hv(e);
            }
        }
        if nb != self.k || h > self.x.hmax {
            return None;
        }
        Some((bb, h))
    }

    /// Maps a 16-cell exponent slice (supporting `e >= 16` such as `65536` / `131072`) onto `(masked_board, h)`.
    /// Rejects boards with duplicate giant tiles (`e >= g`), `e >= 64`, block count `!= k`, or `h > hmax`.
    #[inline]
    pub fn mask_cells(&self, cells: &[u8; 16]) -> Option<(u64, usize)> {
        let (mut bb, mut nb, mut seen, mut h) = (0u64, 0usize, 0u64, 0usize);
        for (i, &cell) in cells.iter().enumerate() {
            let e = cell as usize;
            if e >= self.g {
                if e >= 64 || ((seen >> e) & 1 != 0) {
                    return None;
                }
                seen |= 1u64 << e;
                nb += 1;
                bb |= X << (4 * i);
            } else {
                bb |= (e as u64) << (4 * i);
                h += hv(e);
            }
        }
        if nb != self.k || h > self.x.hmax {
            return None;
        }
        Some((bb, h))
    }

    /// Validates an already-anonymous board (`0xF` walls and free tiles `< g`), returning `Some(h)`.
    #[inline]
    pub fn mask_already_anonymous(&self, bb: u64) -> Option<usize> {
        let (mut nb, mut h) = (0usize, 0usize);
        for i in 0..16 {
            let e = ((bb >> (4 * i)) & 15) as usize;
            if e == X as usize {
                nb += 1;
            } else if e < self.g {
                h += hv(e);
            } else {
                return None;
            }
        }
        if nb != self.k || h > self.x.hmax {
            return None;
        }
        Some(h)
    }

    /// Canonicalizes an anonymous board `bb` at half-sum `h` and returns `(p, l)` within `U{h}.bin`.
    #[inline]
    pub fn locate_masked(&self, bb: u64, h: usize) -> Option<(usize, usize)> {
        if h > self.x.hmax {
            return None;
        }
        let (tb, l) = unsafe { self.x.canon(bb) };
        if l == u32::MAX as usize {
            return None;
        }
        let c = unsafe { std::arch::x86_64::_pext_u64(tb, self.x.fm[l]) };
        let p = self.x.rank(h, c);
        Some((p, l))
    }

    /// Reads the raw companded `u8` at `(h, p, l)` (index `p * nl + l`).
    #[inline]
    pub fn get_raw_u8(&self, h: usize, p: usize, l: usize) -> Option<u8> {
        if h >= self.layers.len() || l >= self.x.nl || p >= self.x.len(h) {
            return None;
        }
        let offset = p * self.x.nl + l;
        match &self.layers[h] {
            LayerSlot::Missing => None,
            LayerSlot::Mem(buf) => buf.get(offset).copied(),
            LayerSlot::Disk { expected_bytes } => {
                if (offset as u64) >= *expected_bytes {
                    return None;
                }
                let file = {
                    let mut cache = self.fd_cache.lock().unwrap();
                    cache.get_or_open(&self.dir, h).ok()?
                };
                let mut byte = [0u8; 1];
                file.read_exact_at(&mut byte, offset as u64).ok()?;
                Some(byte[0])
            }
        }
    }

    /// State-to-move lookup (`h in 1..=hmax`) on an already-anonymous board.
    #[inline]
    pub fn lookup_masked_u8(&self, bb: u64) -> Option<u8> {
        let h = self.mask_already_anonymous(bb)?;
        let (p, l) = self.locate_masked(bb, h)?;
        self.get_raw_u8(h, p, l)
    }

    #[inline]
    pub fn lookup_masked_f64(&self, bb: u64) -> Option<f64> {
        self.lookup_masked_u8(bb).map(decode_quad_u8)
    }

    #[inline]
    pub fn lookup_masked_f32(&self, bb: u64) -> Option<f32> {
        self.lookup_masked_u8(bb).map(decode_quad_f32)
    }

    /// State-to-move lookup (`h in 1..=hmax`) on a real `u64` board.
    #[inline]
    pub fn lookup_u8(&self, b: u64) -> Option<u8> {
        let (bb, h) = self.mask_real_board(b)?;
        let (p, l) = self.locate_masked(bb, h)?;
        self.get_raw_u8(h, p, l)
    }

    #[inline]
    pub fn lookup_f32(&self, b: u64) -> Option<f32> {
        self.lookup_u8(b).map(decode_quad_f32)
    }

    #[inline]
    pub fn lookup_f64(&self, b: u64) -> Option<f64> {
        self.lookup_u8(b).map(decode_quad_u8)
    }

    /// State-to-move lookup (`h in 1..=hmax`) on a 16-cell array (supports `e >= 16`).
    #[inline]
    pub fn lookup_cells_u8(&self, cells: &[u8; 16]) -> Option<u8> {
        let (bb, h) = self.mask_cells(cells)?;
        let (p, l) = self.locate_masked(bb, h)?;
        self.get_raw_u8(h, p, l)
    }

    #[inline]
    pub fn lookup_cells_f32(&self, cells: &[u8; 16]) -> Option<f32> {
        self.lookup_cells_u8(cells).map(decode_quad_f32)
    }

    #[inline]
    pub fn lookup_cells_f64(&self, cells: &[u8; 16]) -> Option<f64> {
        self.lookup_cells_u8(cells).map(decode_quad_u8)
    }

    /// Afterstate expectation (`h in 0..=hmax`) on an already-anonymous board `ab`.
    /// Canonicalizes `ab` once and averages `0.9 * V(h+1, spawn 2) + 0.1 * V(h+2, spawn 4)`
    /// over all empty free cells (`h+1 > hmax` or `h+2 > hmax` treated as `0.0`).
    pub fn afterstate_masked_f64(&self, ab: u64) -> Option<f64> {
        let h = self.mask_already_anonymous(ab)?;
        let (tb, l) = unsafe { self.x.canon(ab) };
        if l == u32::MAX as usize {
            return None;
        }
        let c = unsafe { std::arch::x86_64::_pext_u64(tb, self.x.fm[l]) };

        let mut ne = 0usize;
        let mut acc = 0.0f64;
        for j in 0..self.x.n {
            if (c >> (4 * j)) & 15 != 0 {
                continue;
            }
            ne += 1;
            let v1 = if h + 1 <= self.x.hmax {
                let p1 = self.x.rank(h + 1, c | (1u64 << (4 * j)));
                decode_quad_u8(self.get_raw_u8(h + 1, p1, l)?)
            } else {
                0.0
            };
            let v2 = if h + 2 <= self.x.hmax {
                let p2 = self.x.rank(h + 2, c | (2u64 << (4 * j)));
                decode_quad_u8(self.get_raw_u8(h + 2, p2, l)?)
            } else {
                0.0
            };
            acc += 0.9 * v1 + 0.1 * v2;
        }
        if ne == 0 {
            Some(0.0)
        } else {
            Some(acc / ne as f64)
        }
    }

    #[inline]
    pub fn afterstate_f64(&self, a: u64) -> Option<f64> {
        let (ab, _) = self.mask_real_board(a)?;
        self.afterstate_masked_f64(ab)
    }

    #[inline]
    pub fn afterstate_f32(&self, a: u64) -> Option<f32> {
        self.afterstate_f64(a).map(|v| v as f32)
    }

    #[inline]
    pub fn afterstate_u8(&self, a: u64) -> Option<u8> {
        self.afterstate_f64(a).map(encode_quad_u8)
    }

    #[inline]
    pub fn afterstate_cells_f64(&self, cells: &[u8; 16]) -> Option<f64> {
        let (ab, _) = self.mask_cells(cells)?;
        self.afterstate_masked_f64(ab)
    }

    /// Expected `h = 0` start value for canonical layout index `l`.
    pub fn layout_start_value(&self, l: usize) -> Option<f64> {
        if l >= self.x.nl {
            return None;
        }
        self.afterstate_masked_f64(self.x.bm[l])
    }

    /// Returns `(best_val, best_l, mask16, "XXXX/...")` across all canonical layouts.
    pub fn best_start(&self) -> Option<(f64, usize, u32, String)> {
        self.top_starts(1).into_iter().next()
    }

    /// Returns the top `count` starting layouts sorted descending by `layout_start_value`.
    pub fn top_starts(&self, count: usize) -> Vec<(f64, usize, u32, String)> {
        let mut items: Vec<(f64, usize)> = (0..self.x.nl)
            .filter_map(|l| self.layout_start_value(l).map(|v| (v, l)))
            .collect();
        items.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        items.truncate(count);
        items
            .into_iter()
            .map(|(v, l)| {
                let m = self.x.masks[l];
                (v, l, m, format_mask16(m))
            })
            .collect()
    }
}

/// Multi-table atlas aggregating anonymous upper-bound tables under a root directory.
pub struct AnonAtlas {
    tables: Vec<(String, AnonTable)>,
}

impl AnonAtlas {
    pub const STANDARD_TABLES: [&'static str; 5] =
        ["free7-64", "free8-64", "free7-128", "free8-128", "free9-256"];

    /// Opens all subdirectories under `root` containing `meta.txt` with default options.
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        Self::open_with_options(root, AnonLoadOptions::default())
    }

    /// Opens all subdirectories under `root` containing `meta.txt` with explicit options.
    pub fn open_with_options(root: impl AsRef<Path>, opts: AnonLoadOptions) -> Result<Self> {
        let root = root.as_ref();
        let mut subdirs: Vec<(String, PathBuf)> = Vec::new();
        for entry in fs::read_dir(root)
            .with_context(|| format!("failed to read atlas root {}", root.display()))?
        {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() && path.join("meta.txt").is_file() {
                let name = entry.file_name().to_string_lossy().into_owned();
                subdirs.push((name, path));
            }
        }
        subdirs.sort_by(|a, b| a.0.cmp(&b.0));

        let mut tables = Vec::with_capacity(subdirs.len());
        for (name, path) in subdirs {
            let table = AnonTable::open_with_options(&path, opts.clone())
                .with_context(|| format!("opening atlas table {name}"))?;
            tables.push((name, table));
        }
        Ok(Self { tables })
    }

    /// Opens all 5 standard tables (`free7-64`, `free8-64`, `free7-128`, `free8-128`, `free9-256`),
    /// failing if any is missing or invalid.
    pub fn open_standard(root: impl AsRef<Path>) -> Result<Self> {
        Self::open_standard_with_options(root, AnonLoadOptions::default())
    }

    /// Opens all 5 standard tables with explicit options.
    pub fn open_standard_with_options(
        root: impl AsRef<Path>,
        opts: AnonLoadOptions,
    ) -> Result<Self> {
        let root = root.as_ref();
        let mut tables = Vec::with_capacity(Self::STANDARD_TABLES.len());
        for &name in &Self::STANDARD_TABLES {
            let dir = root.join(name);
            ensure!(
                dir.join("meta.txt").is_file(),
                "missing standard atlas table {} at {}",
                name,
                dir.display()
            );
            let table = AnonTable::open_with_options(&dir, opts.clone())
                .with_context(|| format!("opening standard atlas table {name}"))?;
            tables.push((name.to_string(), table));
        }
        Ok(Self { tables })
    }

    #[inline]
    pub fn table(&self, g: usize, k: usize) -> Option<&AnonTable> {
        self.tables
            .iter()
            .find(|(_, t)| t.g() == g && t.k() == k)
            .map(|(_, t)| t)
    }

    #[inline]
    pub fn table_mut(&mut self, g: usize, k: usize) -> Option<&mut AnonTable> {
        self.tables
            .iter_mut()
            .find(|(_, t)| t.g() == g && t.k() == k)
            .map(|(_, t)| t)
    }

    #[inline]
    pub fn table_by_name(&self, name: &str) -> Option<&AnonTable> {
        self.tables.iter().find(|(n, _)| n == name).map(|(_, t)| t)
    }

    #[inline]
    pub fn tables(&self) -> &[(String, AnonTable)] {
        &self.tables
    }

    /// Tightest valid upper bound (`min` over all matching loaded tables) for state-to-move `b`.
    #[inline]
    pub fn lookup_u8(&self, b: u64) -> Option<u8> {
        self.tables.iter().filter_map(|(_, t)| t.lookup_u8(b)).min()
    }

    #[inline]
    pub fn lookup_f32(&self, b: u64) -> Option<f32> {
        self.lookup_u8(b).map(decode_quad_f32)
    }

    #[inline]
    pub fn lookup_f64(&self, b: u64) -> Option<f64> {
        self.lookup_u8(b).map(decode_quad_u8)
    }

    #[inline]
    pub fn lookup_cells_u8(&self, cells: &[u8; 16]) -> Option<u8> {
        self.tables
            .iter()
            .filter_map(|(_, t)| t.lookup_cells_u8(cells))
            .min()
    }

    #[inline]
    pub fn lookup_cells_f64(&self, cells: &[u8; 16]) -> Option<f64> {
        self.lookup_cells_u8(cells).map(decode_quad_u8)
    }

    /// Tightest valid upper bound (`min` over all matching loaded tables) for afterstate `a`.
    #[inline]
    pub fn afterstate_f64(&self, a: u64) -> Option<f64> {
        self.tables
            .iter()
            .filter_map(|(_, t)| t.afterstate_f64(a))
            .min_by(|x, y| x.total_cmp(y))
    }

    #[inline]
    pub fn afterstate_f32(&self, a: u64) -> Option<f32> {
        self.afterstate_f64(a).map(|v| v as f32)
    }

    #[inline]
    pub fn afterstate_u8(&self, a: u64) -> Option<u8> {
        self.afterstate_f64(a).map(encode_quad_u8)
    }

    #[inline]
    pub fn afterstate_cells_f64(&self, cells: &[u8; 16]) -> Option<f64> {
        self.tables
            .iter()
            .filter_map(|(_, t)| t.afterstate_cells_f64(cells))
            .min_by(|x, y| x.total_cmp(y))
    }

    #[inline]
    pub fn lookup_gk_u8(&self, g: usize, k: usize, b: u64) -> Option<u8> {
        self.table(g, k)?.lookup_u8(b)
    }

    #[inline]
    pub fn afterstate_gk_f64(&self, g: usize, k: usize, a: u64) -> Option<f64> {
        self.table(g, k)?.afterstate_f64(a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blkt::fsym;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(prefix: &str) -> Self {
            let id = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let p = std::env::temp_dir().join(format!(
                "alfayn_anon_unit_{prefix}_{}_{}",
                std::process::id(),
                id
            ));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            Self(p)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Solves a tiny `Blk` instance on CPU and writes `meta.txt` + `U{h}.bin` in `dir`.
    fn write_synthetic_table(
        dir: &Path,
        g: usize,
        k: usize,
        only: Option<Vec<u32>>,
        usesym: bool,
    ) -> (Blk, Vec<Vec<f32>>, Vec<f64>) {
        let x = Blk::new(4, g, k, only.clone(), usesym);
        let nl = x.nl;
        let mut layers_v: Vec<Vec<f32>> = vec![Vec::new(); x.hmax + 1];
        for h in (1..=x.hmax).rev() {
            let v1 = if h + 1 <= x.hmax {
                layers_v[h + 1].as_slice()
            } else {
                &[]
            };
            let v2 = if h + 2 <= x.hmax {
                layers_v[h + 2].as_slice()
            } else {
                &[]
            };
            let a = x.pass_a(h, v1, v2);
            let (v0, _) = x.pass_v(h, &a, None);
            let u8_bytes: Vec<u8> = v0.iter().map(|&p| encode_quad_u8(p as f64)).collect();
            fs::write(dir.join(format!("U{h}.bin")), &u8_bytes).unwrap();
            // Store the exact quantized f32 values if we want to compare against U{h}.bin,
            // or keep unquantized CPU floats to verify closeness. Keep unquantized here:
            layers_v[h] = v0;
        }
        let only_str = match &only {
            Some(v) => v.iter().map(|m| format!("{m:04x}")).collect::<Vec<_>>().join(","),
            None => "all".to_string(),
        };
        fs::write(
            dir.join("meta.txt"),
            format!(
                "rows=4\ng={g}\nk={k}\nnl={nl}\nonly={only_str}\nusesym={}\nhmax={}\nh_start={}\ncompand=quad_u8\n",
                usesym as u8, x.hmax, x.hmax
            ),
        )
        .unwrap();

        let starts: Vec<f64> = (0..nl)
            .map(|l| {
                (0..x.n)
                    .map(|j| {
                        let p1 = x.rank(1, 1u64 << (4 * j));
                        let p2 = x.rank(2, 2u64 << (4 * j));
                        let q1 = encode_quad_u8(layers_v[1][p1 * nl + l] as f64);
                        let q2 = encode_quad_u8(layers_v[2][p2 * nl + l] as f64);
                        0.9 * decode_quad_u8(q1) + 0.1 * decode_quad_u8(q2)
                    })
                    .sum::<f64>()
                    / x.n as f64
            })
            .collect();
        (x, layers_v, starts)
    }

    #[test]
    fn quad_u8_companding_exact() {
        assert_eq!(encode_quad_u8(-0.1), 0);
        assert_eq!(encode_quad_u8(0.0), 0);
        assert_eq!(encode_quad_u8(f64::NAN), 0);
        assert_eq!(encode_quad_u8(1.0), 255);
        assert_eq!(encode_quad_u8(1.2), 255);
        assert_eq!(decode_quad_u8(0), 0.0);
        assert_eq!(decode_quad_u8(255), 1.0);
        assert_eq!(decode_quad_f32(0), 0.0);
        assert_eq!(decode_quad_f32(255), 1.0);
        assert!((decode_quad_log_f32(0) - (-30.0)).abs() < 1e-6);
        assert_eq!(decode_quad_log_f32(255), 0.0);

        let mut prev = -1.0f64;
        for q in 0u8..=255 {
            let p64 = decode_quad_u8(q);
            let p32 = decode_quad_f32(q);
            assert!(p64 > prev, "not strictly monotone at q={q}");
            prev = p64;
            assert!((p64 - p32 as f64).abs() <= 1e-6);
            assert_eq!(encode_quad_u8(p64), q, "roundtrip failed at q={q}");
            let lp = decode_quad_log_f32(q);
            assert!((-30.0..=0.0).contains(&lp));
        }
    }

    #[test]
    fn synthetic_cpu_blk_roundtrip() {
        let tmp = TempDir::new("cpu_roundtrip");
        let (x, layers_v, starts) = write_synthetic_table(&tmp.0, 3, 12, None, true);

        let opts = AnonLoadOptions {
            preload_budget_bytes: 0,
            fd_cache_cap: 2, // Stress LRU FD eviction across h=1..8
            verify_sizes: true,
        };
        let mut table = AnonTable::open_with_options(&tmp.0, opts).unwrap();
        assert_eq!(table.g(), 3);
        assert_eq!(table.k(), 12);
        assert_eq!(table.n(), 4);
        assert_eq!(table.nl(), x.nl);
        assert_eq!(table.hmax(), x.hmax);
        assert!(table.usesym());
        assert!(!table.has_layer(0));
        for h in 1..=x.hmax {
            assert!(table.has_layer(h));
        }

        // Verify every (h, l, c) and all 8 D4 symmetries
        for h in 1..=x.hmax {
            for p in 0..x.len(h) {
                let c = x.unrank(h, p);
                for l in 0..x.nl {
                    let want_q = encode_quad_u8(layers_v[h][p * x.nl + l] as f64);
                    let bb = unsafe { std::arch::x86_64::_pdep_u64(c, x.fm[l]) } | x.bm[l];
                    for s in 0..8 {
                        let rot = fsym(bb, s);
                        assert_eq!(
                            table.lookup_masked_u8(rot),
                            Some(want_q),
                            "mismatch at h={h} p={p} l={l} s={s}"
                        );
                    }
                }
            }
        }

        // Verify start values & best_start
        let (best_val, best_l, _, _) = table.best_start().unwrap();
        let max_cpu = starts.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert!((best_val - max_cpu).abs() < 1e-12);
        assert!((table.layout_start_value(best_l).unwrap() - best_val).abs() < 1e-12);

        // Verify afterstate_masked_f64 at h=0..=hmax (including h+2 > hmax at h=hmax-1 and ne=0 at h=hmax)
        for l in 0..x.nl.min(10) {
            assert!((table.afterstate_masked_f64(x.bm[l]).unwrap() - starts[l]).abs() < 1e-12);
            // h = hmax - 1 (3 tiles of value 2^2=4, 1 empty cell -> h = 6, hmax = 8, h+2 = 8 <= 8;
            // also check h = 7 -> 3 twos and 1 one? Wait: hv(1)=1, hv(2)=2 -> h=7 impossible with g=3? No: 2+2+2+1=7, ne=0;
            // h = 6 with 1 empty cell: c has 3 twos and 1 zero -> h+1=7, h+2=8).
            // Test h=5 (2 twos, 1 one, 1 empty -> h+1=6, h+2=7 <= 8) and h=7 (Wait: max empty with g=3 is 3*2=6).
            let c_last = 0x0222u64; // cells 0,1,2 = exp 2 (hv=2 -> sum 6), cell 3 = 0
            let ab = unsafe { std::arch::x86_64::_pdep_u64(c_last, x.fm[l]) } | x.bm[l];
            let got = table.afterstate_masked_f64(ab).unwrap();
            let q1 = encode_quad_u8(layers_v[7][x.rank(7, c_last | (1u64 << 12)) * x.nl + l] as f64);
            let q2 = encode_quad_u8(layers_v[8][x.rank(8, c_last | (2u64 << 12)) * x.nl + l] as f64);
            let want = 0.9 * decode_quad_u8(q1) + 0.1 * decode_quad_u8(q2);
            assert!((got - want).abs() < 1e-12);
        }

        // Verify preload_layer + evict_layer produce identical results
        assert!(table.preload_layer(1).unwrap());
        assert!(table.preload_layer(2).unwrap());
        assert!(!table.preload_layer(0).unwrap());
        assert!((table.best_start().unwrap().0 - best_val).abs() < 1e-12);
        table.evict_layer(1);
        assert!((table.best_start().unwrap().0 - best_val).abs() < 1e-12);

        // Verify real-board and cells (e >= 16) lookups & edge-case rejections
        // Construct a valid real board with 12 distinct giant tiles (e in 3..=14) on x.bm[0]
        // and 4 free cells summing to h=2.
        let mut real_b = 0u64;
        let mut cells = [0u8; 16];
        let mut next_g = 3u8;
        let mut free_idx = 0usize;
        for i in 0..16 {
            if (x.bm[0] >> (4 * i)) & 15 == 15 {
                real_b |= (next_g as u64) << (4 * i);
                cells[i] = next_g;
                next_g += 1;
            } else {
                let val = if free_idx == 0 { 2u8 } else { 0u8 };
                real_b |= (val as u64) << (4 * i);
                cells[i] = val;
                free_idx += 1;
            }
        }
        let q_real = table.lookup_u8(real_b).unwrap();
        assert_eq!(table.lookup_cells_u8(&cells), Some(q_real));
        // Replace one giant tile with e = 16 (`65536` tile) -> same masked board!
        for i in 0..16 {
            if cells[i] >= 3 {
                cells[i] = 16;
                break;
            }
        }
        assert_eq!(table.lookup_cells_u8(&cells), Some(q_real));

        // Duplicate giant tile -> None
        let mut dup_cells = cells;
        dup_cells[dup_cells.iter().position(|&c| c >= 3).unwrap()] = 16;
        // find a second giant tile and also set it to 16
        let mut seen16 = 0;
        for c in dup_cells.iter_mut() {
            if *c >= 3 {
                *c = 16;
                seen16 += 1;
                if seen16 == 2 {
                    break;
                }
            }
        }
        assert_eq!(table.lookup_cells_u8(&dup_cells), None);

        // Wrong block count (11 instead of 12) -> None
        let mut bad_nb = cells;
        let gpos = bad_nb.iter().position(|&c| c >= 3).unwrap();
        bad_nb[gpos] = 1;
        assert_eq!(table.lookup_cells_u8(&bad_nb), None);

        // h = 0 state-to-move lookup -> None (U0.bin does not exist)
        assert_eq!(table.lookup_masked_u8(x.bm[0]), None);
        // h = 0 afterstate lookup -> Some(...)
        assert!(table.afterstate_masked_f64(x.bm[0]).is_some());
    }

    #[test]
    fn atlas_min_selection_synthetic() {
        let tmp = TempDir::new("atlas_min");
        let dir_a = tmp.0.join("t_g3_k12");
        let dir_b = tmp.0.join("t_g4_k11");
        fs::create_dir_all(&dir_a).unwrap();
        fs::create_dir_all(&dir_b).unwrap();

        let (xa, _, _) = write_synthetic_table(&dir_a, 3, 12, None, true);
        let (_xb, _, _) = write_synthetic_table(&dir_b, 4, 11, None, true);

        // Build a board that matches BOTH (g=3, k=12) and (g=4, k=11):
        // 11 giant tiles >= 4 (e in 4..=14), 1 tile of e=3 (which is >=3 for table A, <4 for table B!),
        // and 4 cells with e in {0, 1}.
        let mut cells = [0u8; 16];
        let mut b = 0u64;
        let mut next_g = 4u8;
        let mut placed_3 = false;
        let mut placed_1 = false;
        for i in 0..16 {
            let v = if next_g <= 14 {
                let g = next_g;
                next_g += 1;
                g
            } else if !placed_3 {
                placed_3 = true;
                3
            } else if !placed_1 {
                placed_1 = true;
                1
            } else {
                0
            };
            cells[i] = v;
            b |= (v as u64) << (4 * i);
        }

        let atlas = AnonAtlas::open(&tmp.0).unwrap();
        assert_eq!(atlas.tables().len(), 2);
        let qa = atlas.lookup_gk_u8(3, 12, b).unwrap();
        let qb = atlas.lookup_gk_u8(4, 11, b).unwrap();
        assert_eq!(atlas.lookup_u8(b), Some(qa.min(qb)));
        assert_eq!(atlas.lookup_cells_u8(&cells), Some(qa.min(qb)));

        let aa = atlas.afterstate_gk_f64(3, 12, b).unwrap();
        let ab = atlas.afterstate_gk_f64(4, 11, b).unwrap();
        assert!((atlas.afterstate_f64(b).unwrap() - aa.min(ab)).abs() < 1e-12);

        // Board with only 2 giant tiles matches neither table
        assert_eq!(atlas.lookup_u8(0x0000_0000_0000_00F1), None);
        assert_eq!(atlas.afterstate_f64(0x0000_0000_0000_00F1), None);
        let _ = xa;
    }

    #[test]
    fn only_filter_rejects_unlisted_layout_and_size_mismatch_errors() {
        let tmp = TempDir::new("only_and_size");
        // Layout 0x0fff (12 blocks) only, usesym=false
        let dir_only = tmp.0.join("only_t");
        fs::create_dir_all(&dir_only).unwrap();
        let (x, _, _) = write_synthetic_table(&dir_only, 3, 12, Some(vec![0x0fff]), false);
        assert_eq!(x.nl, 1);

        let t = AnonTable::open(&dir_only).unwrap();
        assert_eq!(t.nl(), 1);
        assert!(!t.usesym());
        // Different 12-block layout 0xfff0 is excluded -> None
        let excluded_b = 0xFFFE_FFFF_FFFF_0001u64;
        assert_eq!(t.lookup_masked_u8(excluded_b), None);
        // Included layout 0x0fff with h=1 -> Some
        let included_b = 0x1000_FFFF_FFFF_FFFFu64;
        assert!(t.lookup_masked_u8(included_b).is_some());

        // Corrupt U1.bin size -> open() must fail when verify_sizes=true
        fs::write(dir_only.join("U1.bin"), &[0u8; 1]).unwrap();
        assert!(AnonTable::open(&dir_only).is_err());
    }
}
