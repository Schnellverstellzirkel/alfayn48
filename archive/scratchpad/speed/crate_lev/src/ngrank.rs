//! ngrank (2026-11-24): a perfect ranking of the contents without a gap. A content is n free tiles of exponent 0..g-1
//! (packed four bits each, as in blkt). It has no gap when every level 1..g-1 is present. Inside a layer (half-sum h)
//! the contents without a gap get the ranks 0..len(h)-1, so a table of values over them has no hole.
//! Method: chunks of four tiles, as blkt. A chunk pattern has a class (q = its set of levels, v = its half-sum), the
//! classes are ordered by q and then v, and t[j][r][x] counts the contents of chunks 0..=j with half-sum r whose levels
//! cover the set x. a[j][(r * P + need) * P + q] is the number of contents ranked before any whose chunk j has the set q.
pub struct NgRank {
    pub n: usize, pub g: usize, pub m: usize, pub hmax: usize, pp: usize,
    /// per chunk: per pattern (q, v, index in its class), u16::MAX q = not a valid pattern
    pq: Vec<Vec<u16>>, pv: Vec<Vec<u16>>, pi: Vec<Vec<u32>>,
    /// per chunk, per q: the half-sums of its classes (increasing) and their sizes, and the patterns of each class
    cv: Vec<Vec<Vec<(u16, u32)>>>, cl: Vec<Vec<Vec<Vec<u16>>>>,
    t: Vec<Vec<u64>>, a: Vec<Vec<u64>>,
}
fn hv(e: usize) -> usize { if e == 0 { 0 } else { 1 << (e - 1) } }
impl NgRank {
    pub fn new(n: usize, g: usize, hmax: usize) -> NgRank {
        assert!(g >= 2 && g <= 9 && n >= 1 && n <= 16);
        let m = (n + 3) / 4; let pp = 1usize << (g - 1); let full = pp - 1;
        let (mut pq, mut pv, mut pi): (Vec<Vec<u16>>, Vec<Vec<u16>>, Vec<Vec<u32>>) = (Vec::new(), Vec::new(), Vec::new()); let mut cv: Vec<Vec<Vec<(u16, u32)>>> = Vec::new(); let mut cl: Vec<Vec<Vec<Vec<u16>>>> = Vec::new();
        for j in 0..m { let len = (n - 4 * j).min(4);
            let mut q0 = vec![u16::MAX; 1 << 16]; let mut v0 = vec![0u16; 1 << 16]; let mut i0 = vec![0u32; 1 << 16];
            let mut by: Vec<std::collections::BTreeMap<u16, Vec<u16>>> = vec![Default::default(); pp];
            for p in 0..1usize << (4 * len) { let (mut s, mut q, mut ok) = (0usize, 0usize, true);
                for i in 0..len { let d = (p >> (4 * i)) & 15; if d >= g { ok = false; break; } s += hv(d); if d > 0 { q |= 1 << (d - 1); } }
                if !ok || s > hmax { continue; } let e = by[q].entry(s as u16).or_default(); i0[p] = e.len() as u32; e.push(p as u16); q0[p] = q as u16; v0[p] = s as u16; }
            cv.push(by.iter().map(|b| b.iter().map(|(&v, l)| (v, l.len() as u32)).collect()).collect());
            cl.push(by.into_iter().map(|b| b.into_values().collect()).collect());
            pq.push(q0); pv.push(v0); pi.push(i0); }
        let (mut t, mut a): (Vec<Vec<u64>>, Vec<Vec<u64>>) = (Vec::new(), Vec::new());
        for j in 0..m {
            let prev = |r: isize, x: usize, t: &Vec<Vec<u64>>| -> u64 { if r < 0 { 0 } else if j == 0 { (r == 0 && x == 0) as u64 } else { t[j - 1][r as usize * pp + x] } };
            let mut tj = vec![0u64; (hmax + 1) * pp]; let mut aj = vec![0u64; (hmax + 1) * pp * pp];
            for r in 0..=hmax { for need in 0..pp { let mut acc = 0u64;
                for q in 0..pp { aj[(r * pp + need) * pp + q] = acc;
                    for &(v, c) in &cv[j][q] { acc += c as u64 * prev(r as isize - v as isize, need & !q, &t); } }
                tj[r * pp + need] = acc; } }
            let _ = full; t.push(tj); a.push(aj); }
        NgRank { n, g, m, hmax, pp, pq, pv, pi, cv, cl, t, a }
    }
    #[inline(always)] fn prev(&self, j: usize, r: isize, x: usize) -> u64 { if r < 0 { 0 } else if j == 0 { (r == 0 && x == 0) as u64 } else { unsafe { *self.t.get_unchecked(j - 1).get_unchecked(r as usize * self.pp + x) } } }
    /// number of contents without a gap at half-sum h
    pub fn len(&self, h: usize) -> usize { if h > self.hmax { 0 } else { self.t[self.m - 1][h * self.pp + self.pp - 1] as usize } }
    /// the levels 1..g-1 present in a content (bit e-1 = level e)
    #[inline(always)] pub fn levels(&self, c: u64) -> usize { let mut q = 0; for i in 0..self.n { let d = (c >> (4 * i)) & 15; if d > 0 { q |= 1 << (d - 1); } } q }
    /// rank of a content of half-sum h; None = it has a gap (or is not a content of that layer)
    #[inline(always)] pub fn rank(&self, h: usize, c: u64) -> Option<usize> { unsafe {
        let pp = self.pp; let (mut r, mut need, mut k) = (h as isize, pp - 1, 0u64);
        for j in (0..self.m).rev() { let p = (c >> (16 * j)) as usize & 0xFFFF; let q = *self.pq.get_unchecked(j).get_unchecked(p) as usize; if q == 0xFFFF || r < 0 { return None; }
            let v = *self.pv.get_unchecked(j).get_unchecked(p) as isize;
            k += *self.a.get_unchecked(j).get_unchecked((r as usize * pp + need) * pp + q); let x = need & !q;
            for &(v2, cn) in self.cv.get_unchecked(j).get_unchecked(q) { if v2 as isize >= v { break; } k += cn as u64 * self.prev(j, r - v2 as isize, x); }
            k += *self.pi.get_unchecked(j).get_unchecked(p) as u64 * self.prev(j, r - v, x); need = x; r -= v; }
        if r != 0 || need != 0 { None } else { Some(k as usize) } } }
    pub fn unrank(&self, h: usize, i: usize) -> u64 {
        let pp = self.pp; let (mut r, mut need, mut k, mut c) = (h as isize, pp - 1, i as u64, 0u64);
        for j in (0..self.m).rev() { let base = (r as usize * pp + need) * pp; let row = &self.a[j][base..base + pp];
            let mut q = 0; while q + 1 < pp && row[q + 1] <= k { q += 1; } k -= row[q]; let x = need & !q;
            let mut found = false;
            for (ci, &(v, cn)) in self.cv[j][q].iter().enumerate() { let per = self.prev(j, r - v as isize, x); let tot = cn as u64 * per;
                if k < tot { let idx = (k / per) as usize; k %= per; c |= (self.cl[j][q][ci][idx] as u64) << (16 * j); r -= v as isize; found = true; break; } k -= tot; }
            assert!(found); need = x; }
        c }
}
