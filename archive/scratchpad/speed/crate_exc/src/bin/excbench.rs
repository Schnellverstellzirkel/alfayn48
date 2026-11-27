//! excbench (architecture agent, 2026-11-24, round 4 pick 1 + 2): one layer of a block table (repr_zread::BlockZ) rebuilt as a
//! succinct exception store: offsets per 4,096 states (u32), the low 12 bits of every stored state (u16, sorted), its 4-bit mask, and
//! a blocked Bloom gate (512-bit blocks, 6 bits a key, about 10 bits a key). Checks that the store gives BlockZ::read's mask on every
//! stored state and on random states, then times random queries on both.
//! excbench DIR/F H QUERIES
use g2048::repr_zread::BlockZ;
use std::time::Instant;
struct Rng(u64); impl Rng { fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } }
fn mix(x: u64) -> u64 { let mut z = x.wrapping_add(0x9E3779B97F4A7C15); z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
struct Store { off: Vec<u32>, low: Vec<u16>, msk: Vec<u8>, gate: Vec<[u64; 8]> }
impl Store {
    fn build(e: &[(usize, u8)], nblk: usize) -> Store {
        let mut off = vec![0u32; nblk + 1]; for &(i, _) in e { off[i / 4096 + 1] += 1; } for q in 0..nblk { off[q + 1] += off[q]; }
        let low: Vec<u16> = e.iter().map(|x| (x.0 % 4096) as u16).collect(); let mut msk = vec![0u8; (e.len() + 1) / 2];
        for (k, x) in e.iter().enumerate() { msk[k / 2] |= x.1 << (4 * (k & 1)); }
        let nb = ((e.len() * 10 + 511) / 512).max(1); let mut gate = vec![[0u64; 8]; nb];
        for &(i, _) in e { let h = mix(i as u64); let bl = &mut gate[(h % nb as u64) as usize]; for j in 0..6 { let b = (h >> (10 + 9 * j)) & 511; bl[(b / 64) as usize] |= 1 << (b % 64); } }
        Store { off, low, msk, gate } }
    #[inline] fn gate_in(&self, i: usize) -> bool { let h = mix(i as u64); let bl = &self.gate[(h % self.gate.len() as u64) as usize];
        (0..6).all(|j| { let b = (h >> (10 + 9 * j)) & 511; bl[(b / 64) as usize] >> (b % 64) & 1 == 1 }) }
    #[inline] fn get(&self, i: usize, gated: bool) -> u8 { if gated && !self.gate_in(i) { return 0; } let q = i / 4096; if q + 1 >= self.off.len() { return 0; }
        let (a, b) = (self.off[q] as usize, self.off[q + 1] as usize); let r = (i % 4096) as u16;
        match self.low[a..b].binary_search(&r) { Ok(k) => { let k = a + k; (self.msk[k / 2] >> (4 * (k & 1))) & 15 }, Err(_) => 0 } }
    fn bytes(&self) -> (usize, usize) { (self.off.len() * 4 + self.low.len() * 2 + self.msk.len(), self.gate.len() * 64) }
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (dir, h, nq): (&str, usize, usize) = (&a[1], a[2].parse().unwrap(), a[3].parse().unwrap());
    let z = BlockZ::open(dir, h).expect("no block layer"); let (n, nblk) = (z.states(), z.nblocks());
    let disk = std::fs::metadata(format!("{dir}/L{h}.zk")).unwrap().len() + std::fs::metadata(format!("{dir}/L{h}.zo")).unwrap().len();
    let t0 = Instant::now(); let mut e: Vec<(usize, u8)> = Vec::new(); for q in 0..nblk { e.extend(z.block(q)); }
    let st = Store::build(&e, nblk); let (sb, gb) = st.bytes();
    println!("excbench | {dir} L{h}: {n} states, {} stored ({:.4}%), block file {:.1} MB ({:.2} bytes a stored state) | store {:.1} MB ({:.2} bytes a stored state) + gate {:.1} MB | built in {:.1} s",
        e.len(), 100.0 * e.len() as f64 / n as f64, disk as f64 / 1e6, disk as f64 / e.len().max(1) as f64, sb as f64 / 1e6, sb as f64 / e.len().max(1) as f64, gb as f64 / 1e6, t0.elapsed().as_secs_f64());
    // check: every stored state, and random states
    let mut bad = 0usize; for &(i, m) in &e { if st.get(i, true) != m || st.get(i, false) != m { bad += 1; } }
    let mut rng = Rng(0x1234_5678_9abc_def1); let rs: Vec<usize> = (0..nq).map(|_| (rng.next() % n as u64) as usize).collect();
    for &i in rs.iter().take(nq.min(20000)) { if st.get(i, true) != z.read(i) { bad += 1; } }
    println!("excbench | check: {} stored states and {} random states, {bad} differ from BlockZ::read", e.len(), nq.min(20000));
    // timing: random states (mostly not stored) and stored states
    let es: Vec<usize> = (0..nq).map(|_| e[(rng.next() % e.len().max(1) as u64) as usize].0).collect();
    for (nm, qs) in [("random", &rs), ("stored", &es)] {
        let t = Instant::now(); let mut s = 0u64; for &i in qs.iter().take(nq.min(20000)) { s += z.read(i) as u64; } let tz = t.elapsed().as_secs_f64() / nq.min(20000) as f64;
        let t = Instant::now(); let mut s1 = 0u64; for &i in qs.iter() { s1 += st.get(i, false) as u64; } let ts = t.elapsed().as_secs_f64() / nq as f64;
        let t = Instant::now(); let mut s2 = 0u64; for &i in qs.iter() { s2 += st.get(i, true) as u64; } let tg = t.elapsed().as_secs_f64() / nq as f64;
        let fp = if nm == "random" { qs.iter().filter(|&&i| st.gate_in(i)).count() as f64 / nq as f64 } else { 1.0 };
        println!("excbench | {nm} queries: BlockZ {:.0} ns, store {:.0} ns, gate + store {:.0} ns (gate passes {:.4}) | checksums {s} {s1} {s2}", tz * 1e9, ts * 1e9, tg * 1e9, fp); }
}
