//! setsim: a model of the cache sets that the weight reads of the 3-ply search use, on 2 MiB pages and on 4 KiB pages
//! (speed agent, 2026-11-17). No timing: it counts.
//!   setsim NET POOL BOARDS     (environment of the network set; the weights are not read, only their addresses)
//! The search evaluates the leaves of one chance node in groups of 16 boards: 1,024 weight lines are prefetched, then
//! read. A line that has left the L1, the L2 and the L3 before it is read must come from memory a second time.
//! Model: L1 64 sets of 8 lines (set = address bits 6 to 11), L2 2,048 sets of 8 (bits 6 to 16 of the physical address),
//! L3 16,384 sets of 16 (bits 6 to 19), a line evicted from one level goes to the next, least recently used first.
//! Mapping `2 MiB`: the physical address keeps bits 0 to 20 of the virtual one. Mapping `4 KiB`: bits 12 and up come
//! from a hash of the page number (the kernel hands out scattered frames). Mapping `2 MiB, index scrambled`: the
//! line number inside a table (the index without its low 4 bits) goes through a mixing function first (a one-to-one
//! relabelling of the lines; the 16 weights of a line stay together).
use g2048::{board::*, net::{idx8, syms, Net}};
struct Level { sets: usize, ways: usize, tag: Vec<u64>, age: Vec<u32>, clock: u32 }
impl Level {
    fn new(sets: usize, ways: usize) -> Self { Level { sets, ways, tag: vec![u64::MAX; sets * ways], age: vec![0; sets * ways], clock: 0 } }
    /// remove the line if present
    fn take(&mut self, line: u64) -> bool { let s = (line as usize % self.sets) * self.ways; for w in 0..self.ways { if self.tag[s + w] == line { self.tag[s + w] = u64::MAX; return true; } } false }
    /// insert the line, return the evicted one
    fn put(&mut self, line: u64) -> Option<u64> { self.clock += 1; let s = (line as usize % self.sets) * self.ways; let mut v = 0;
        for w in 0..self.ways { if self.tag[s + w] == u64::MAX { v = w; break; } if self.age[s + w] < self.age[s + v] { v = w; } }
        let old = self.tag[s + v]; self.tag[s + v] = line; self.age[s + v] = self.clock; if old == u64::MAX { None } else { Some(old) } }
}
struct Caches { l1: Level, l2: Level, l3: Level }
impl Caches {
    /// `share`: how many threads share the L3 (each gets 1/share of its sets)
    fn new(share: usize) -> Self { Caches { l1: Level::new(64, 8), l2: Level::new(2048, 8), l3: Level::new(16384 / share, 16) } }
    /// touch a line (physical line number; the L1 set uses the low 6 bits, which are the same in both mappings): true if it was in a cache
    fn touch(&mut self, line: u64) -> bool { let hit = self.l1.take(line) || self.l2.take(line) || self.l3.take(line);
        if let Some(a) = self.l1.put(line) { if let Some(b) = self.l2.put(a) { self.l3.put(b); } } hit }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pool: Vec<u64> = std::fs::read(&a[2]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let nb: usize = a[3].parse().unwrap();
    let n = std::fs::metadata(&a[1]).unwrap().len() as usize / 4;
    let net = Net::from_weights(vec![0f32; n], "8x6"); let tb = Tables::new();   // the zero pages are never touched
    // the leaf lists of the chance nodes of depth 1, in search order, each without its own repeats and without the leaves still in a leaf table of 8,192 slots
    let mut groups: Vec<Vec<u64>> = Vec::new(); let mut lc = vec![u64::MAX; 1 << 13];
    for &b in &pool[..nb] { for d in 0..4 { let (x, _) = tb.mv(b, d); if x == b { continue; }
        for i in 0..16 { if (x >> (4 * i)) & 0xF != 0 { continue; } for t in [1u64, 2] { let s = x | t << (4 * i);
            for d2 in 0..4 { let (x2, _) = tb.mv(s, d2); if x2 == s { continue; } let mut todo = Vec::new();
                for i2 in 0..16 { if (x2 >> (4 * i2)) & 0xF != 0 { continue; } for t2 in [1u64, 2] { let s2 = x2 | t2 << (4 * i2);
                    for d3 in 0..4 { let (x3, _) = tb.mv(s2, d3); if x3 == s2 { continue; } let h = (x3.wrapping_mul(0x9E3779B97F4A7C15) >> 51) as usize; if lc[h] != x3 { lc[h] = x3; todo.push(x3); } } } }
                for c in todo.chunks(16) { groups.push(c.to_vec()); } } } } } }
    let leaves: usize = groups.iter().map(|g| g.len()).sum();
    println!("setsim: {} boards, {} leaves in {} prefetch groups ({:.1} leaves per group)", nb, leaves, groups.len(), leaves as f64 / groups.len() as f64);
    for share in [8usize] { println!("  L3 shared by {share} thread(s):");
    for (name, mode) in [("2 MiB pages", 0), ("4 KiB pages", 1), ("2 MiB pages, lines scrambled", 2), ("2 MiB pages, pages scrambled", 3), ("4 KiB pages, lines scrambled", 4),
        ("2 MiB, line ^ line>>7", 10), ("2 MiB, line ^ line>>10", 11), ("2 MiB, line ^ line>>6 ^ line>>12", 12), ("2 MiB, line ^ line>>5 ^ line>>10 ^ line>>15", 13),
        ("2 MiB, line*odd then ^ >>10", 14), ("2 MiB, bits of the line reversed", 15), ("2 MiB, line ^ line>>4 ^ line>>8 ^ line>>12 ^ line>>16", 16)] {
        let mut c = Caches::new(share); let (mut pf, mut dm, mut reads, mut sets) = (0u64, 0u64, 0u64, 0u64);
        for g in &groups { let mut lines: Vec<u64> = Vec::with_capacity(1024);
            for &b in g { let base = net.stage_base(b); for x in syms(b) { let i8 = idx8(x); for p in 0..8 { let mut i = i8[p];
                if mode == 2 { let mut l = i >> 4; l ^= l >> 10; l = l.wrapping_mul(0x9E3779B1) & 0xFFFFF; l ^= l >> 10; l = l.wrapping_mul(0x85EBCA6B) & 0xFFFFF; l ^= l >> 10; i = (i & 15) | (l << 4); }   // a one-to-one mixing of the 20-bit line number; the 16 weights of a line stay together
                if mode == 3 { let l = i >> 4; let mut q = l >> 6; q ^= q >> 7; q = q.wrapping_mul(0x9E3779B1) & 0x3FFF; q ^= q >> 7; q = q.wrapping_mul(0x85EBCA6B) & 0x3FFF; q ^= q >> 7; i = (i & 15) | (((q << 6) | (l & 63)) << 4); }
                if mode == 4 { let mut l = i >> 4; l ^= l >> 10; l = l.wrapping_mul(0x9E3779B1) & 0xFFFFF; l ^= l >> 10; l = l.wrapping_mul(0x85EBCA6B) & 0xFFFFF; l ^= l >> 10; i = (i & 15) | (l << 4); }
                if mode >= 10 { let l = i >> 4; let m = 0xFFFFFusize;
                    let l2 = match mode { 10 => l ^ (l >> 7), 11 => l ^ (l >> 10), 12 => l ^ (l >> 6) ^ (l >> 12), 13 => l ^ (l >> 5) ^ (l >> 10) ^ (l >> 15),
                        14 => { let x = l.wrapping_mul(0x9E3779B1) & m; x ^ (x >> 10) }, 15 => (l as u32).reverse_bits() as usize >> 12, _ => l ^ (l >> 4) ^ (l >> 8) ^ (l >> 12) ^ (l >> 16) };
                    i = (i & 15) | ((l2 & m) << 4); }
                let v = (4 * (base + ((p << 24) | i))) as u64;   // byte address inside the weights
                let phys = if mode == 1 || mode == 4 { ((v >> 12).wrapping_mul(0x9E3779B97F4A7C15) >> 20 << 12) | (v & 0xFFF) } else { v };
                lines.push(phys >> 6); } } }
            let mut s2: Vec<u64> = lines.iter().map(|l| l % 2048).collect(); s2.sort(); s2.dedup(); sets += s2.len() as u64;
            for &l in &lines { if !c.touch(l) { pf += 1; } }            // the prefetches
            for &l in &lines { reads += 1; if !c.touch(l) { dm += 1; } }   // the reads
        }
        println!("   {name:30}: {:.1} L2 sets used per group of {:.0} lines | from memory per 1,000 reads: {:.1} by a prefetch, {:.1} again by the read itself",
            sets as f64 / groups.len() as f64, reads as f64 / groups.len() as f64, 1000.0 * pf as f64 / reads as f64, 1000.0 * dm as f64 / reads as f64);
    } }
}
