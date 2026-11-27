// repr_mdd SPEC POLFILE [VALFILE] (data agent, 2026-11-23, coordinator's symbolic-set question): the size of an exact
// frame table as a reduced decision diagram, against its explicit size.
//
// A frame table (src/tb.rs) holds, for every placement p and every content of the n free cells (digit j = exponent in
// free cell j, below g), a move (2 bits, .pol) and a value (f32, .val). Read as words [p, d(n-1), ..., d(0), symbol],
// all of the same length, the table is a finite language; its minimal acyclic automaton is the reduced multi-valued
// decision diagram (MDD) with the variable order p, d(n-1), ..., d(0), and the symbol at the end makes it
// multi-terminal (an MTBDD with one terminal per move or per value). Words come in lexicographic order (digit n-1 most
// significant, the rank order of tb.rs), so the automaton is built incrementally (Daciuk, Mihov, Watson and Watson,
// "Incremental construction of minimal acyclic finite-state automata", Computational Linguistics 26(1), 2000).
// Diagrams: the moves; the values in full (the 4 bytes of the f32 as 4 more levels: lossless); the values cut to their
// top 16 bits (bfloat16, a lossy view of how much of the size is value detail).
use g2048::tb::Tb;
use std::collections::HashMap;

// registered states keep their edges only as the key of the register (they never change again); states of the
// current path are reused through a free list, so memory is the register plus the path.
struct Dawg { edges: Vec<Vec<(u16, u32)>>, reg: HashMap<Vec<(u16, u32)>, u32>, path: Vec<u32>, prev: Vec<u16>, nedges: usize, free: Vec<u32> }
impl Dawg {
    fn new() -> Self { Dawg { edges: vec![vec![]], reg: HashMap::new(), path: vec![0], prev: vec![], nedges: 0, free: vec![] } }
    fn fresh(&mut self) -> u32 { if let Some(q) = self.free.pop() { return q; } self.edges.push(vec![]); (self.edges.len() - 1) as u32 }
    // replace or register the states of the current path deeper than `keep`
    fn settle(&mut self, keep: usize) {
        while self.path.len() - 1 > keep {
            let s = self.path.pop().unwrap(); let parent = *self.path.last().unwrap();
            let sig = std::mem::take(&mut self.edges[s as usize]);
            let id = match self.reg.get(&sig) { Some(&q) => { self.free.push(s); q }
                None => { self.nedges += sig.len(); self.reg.insert(sig, s); s } };
            self.edges[parent as usize].last_mut().unwrap().1 = id;
        }
    }
    fn add(&mut self, w: &[u16]) {
        let common = w.iter().zip(&self.prev).take_while(|(a, b)| a == b).count();
        assert!(self.prev.is_empty() || (common < w.len() && w[common] > self.prev[common]), "words must be distinct and sorted");
        self.settle(common);
        for &c in &w[common..] { let q = self.fresh(); let s = *self.path.last().unwrap(); self.edges[s as usize].push((c, q)); self.path.push(q); }
        self.prev.clear(); self.prev.extend_from_slice(w);
    }
    /// (nodes, edges) of the reduced diagram, the root included
    fn finish(&mut self) -> (usize, usize) { self.settle(0); (self.reg.len() + 1, self.nedges + self.edges[0].len()) }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let tb = Tb::load(&a[1], usize::MAX); let np = tb.cbs.len(); let (n, g) = (tb.n, tb.g as usize);
    let pol = std::fs::read(&a[2]).unwrap();
    let val = a.get(3).map(|p| { let f = std::fs::File::open(p).unwrap(); unsafe { memmap(&f) } });
    let total: usize = (0..=tb.hmax).map(|h| tb.lsize[h]).sum::<usize>() * np;
    println!("{}: g {g}, {n} free cells, {np} placements, {total} contents; explicit: moves {} MB at 2 bits, values {} MB at 4 bytes",
        a[1], total / 4 >> 20, total * 4 >> 20);
    let mut dm = Dawg::new(); let mut dv = Dawg::new(); let mut db = Dawg::new();
    let mut w: Vec<u16> = vec![0; n + 2]; let mut wv: Vec<u16> = vec![0; n + 5]; let mut wb: Vec<u16> = vec![0; n + 3];
    // the value diagrams cost more memory than the 4 GB a job gets on the 57M-content table (killed 2026-11-23 15:46), so by
    // default the values are measured by their distinct count and order-0 entropy (a floor for any coding that sees one
    // value at a time); MDD_VALUES=dawg builds the value diagrams as well
    let vdawg = std::env::var("MDD_VALUES").map(|v| v == "dawg").unwrap_or(false); let mut hist: HashMap<u32, u64> = HashMap::new();
    let gn = g.pow(n as u32); let t0 = std::time::Instant::now(); let mut seen = 0usize;
    for p in 0..np {
        for c in 0..gn {
            let mut d = [0u8; 16]; let mut x = c; let mut h = 0usize; let mut ok = true;
            for j in 0..n { d[j] = (x % g) as u8; x /= g; if (d[j] as usize) >= tb.capj[j] { ok = false; } h += g2048::tb::hval(d[j] as usize); }
            if !ok || h > tb.hmax { continue; }
            let i = p * tb.lsize[h] + tb.rank(&d, h); seen += 1;
            let mv = (pol[tb.poff[h] as usize + i / 4] >> (2 * (i & 3))) & 3;
            w[0] = p as u16; for j in 0..n { w[1 + j] = d[n - 1 - j] as u16; } w[n + 1] = mv as u16; dm.add(&w);
            if let Some(v) = &val { let o = tb.voff[h] as usize + 4 * i; let bits = u32::from_le_bytes(v[o..o + 4].try_into().unwrap());
                *hist.entry(bits).or_insert(0) += 1; if !vdawg { continue; } wv[..n + 1].copy_from_slice(&w[..n + 1]); for k in 0..4 { wv[n + 1 + k] = ((bits >> (24 - 8 * k)) & 0xFF) as u16; } dv.add(&wv);
                wb[..n + 1].copy_from_slice(&w[..n + 1]); wb[n + 1] = (bits >> 24) as u16; wb[n + 2] = ((bits >> 16) & 0xFF) as u16; db.add(&wb); }
        }
        eprintln!("placement {p} done, {:.0} s", t0.elapsed().as_secs_f64());
    }
    assert_eq!(seen, total, "every content once");
    let rep = |name: &str, d: &mut Dawg, explicit: usize| { let (s, e) = d.finish();
        println!("{name:<22} {s} nodes, {e} edges; at 5 bytes an edge {:.1} MB against {:.1} MB explicit ({:.3})", e as f64 * 5.0 / 1048576.0, explicit as f64 / 1048576.0, e as f64 * 5.0 / explicit as f64); };
    rep("moves", &mut dm, total / 4);
    if val.is_some() { let t = total as f64; let hb: f64 = hist.values().map(|&c| { let q = c as f64 / t; -q * q.log2() }).sum();
        let mut hb16: HashMap<u32, u64> = HashMap::new(); for (&b, &c) in &hist { *hb16.entry(b >> 16).or_insert(0) += c; }
        let h16: f64 = hb16.values().map(|&c| { let q = c as f64 / t; -q * q.log2() }).sum();
        println!("values: {} distinct f32 ({} distinct top 16 bits); order-0 entropy {hb:.2} bits a value ({:.1} MB, {:.3} of explicit), top 16 bits {h16:.2} bits ({:.1} MB)",
            hist.len(), hb16.len(), hb * t / 8.0 / 1048576.0, hb / 32.0, h16 * t / 8.0 / 1048576.0); }
    if val.is_some() && vdawg { rep("values, f32 lossless", &mut dv, total * 4); rep("values, top 16 bits", &mut db, total * 2); }
}

unsafe fn memmap(f: &std::fs::File) -> &'static [u8] {
    extern "C" { fn mmap(a: *mut u8, l: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8; }
    use std::os::unix::io::AsRawFd; let len = f.metadata().unwrap().len() as usize;
    let p = mmap(std::ptr::null_mut(), len, 1, 2, f.as_raw_fd(), 0); assert!(!p.is_null() && p as isize != -1);
    std::slice::from_raw_parts(p, len)
}
