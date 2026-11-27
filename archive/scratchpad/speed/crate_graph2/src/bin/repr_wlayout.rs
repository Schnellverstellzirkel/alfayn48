// repr_wlayout NET ARCH NODEDUMP [WARPS_FOR_SEARCH] (data agent, 2026-11-23): how many 32-byte sectors the card's value
// kernel reads per leaf, and how many it would read with another lossless layout of the weight tables.
//
// The leaves are rebuilt from a node dump (G2048_NODEDUMP, src/fastgpu.rs: u64 n, then n chance nodes): every empty cell,
// tiles 2 and 4, the four moves, distinct afterstates per request, in the card's order (bucket by the cells of
// SORT_DEFAULT "569a", the first cell highest; inside a bucket the order in which the insert appended them: node, cell, tile, move).
// A warp is 32 consecutive leaves; one warp load is one (symmetry, tuple) pair of the 64 loads of value(). A layout
// is a bijection of the 24-bit tuple index; the value of every leaf is the same sum in the same order, so the same bits.
//
// Measures, per layout:
//   sectors per warp load  distinct 32-byte sectors of the 32 lanes (the L1 to L2 requests of one load instruction)
//   L2 misses per leaf     a 32 MiB 16-way sector-LRU L2 (this card's AD107: cuDeviceGetAttribute 38 = 33554432; the
//                          persisting part can be at most 22 MiB, attribute 108), warm across requests, warp order
//   skew                   the share of L2 requests that the hottest sectors take, and the misses with the hottest P MiB
//                          pinned (CUDA access-policy window, persisting lines) and an LRU of 32 - P MiB for the rest
// Layouts:
//   live            index = cells in pattern order, cell j in bits 4j..4j+3 (the sector = all but the low 3 bits)
//   low cell c      the same with tuple cell c moved to the lowest nibble (a reorder of the pattern: free in the kernel)
//   bits            a greedy choice, per tuple, of the 3 index bits that form the offset inside the sector (any 3 of 24)
use g2048::board::{count_empty, Tables};
use g2048::net::{syms, Net};
use std::collections::HashMap;

struct L2 { sets: Vec<Vec<u64>>, ways: usize }
impl L2 {
    fn new(bytes: usize, ways: usize) -> Self { let n = bytes / 32 / ways; L2 { sets: vec![Vec::with_capacity(ways); n], ways } }
    fn touch(&mut self, sec: u64) -> bool {
        let n = self.sets.len() as u64; let h = (sec.wrapping_mul(0x9E3779B97F4A7C15) >> 20) % n; let s = &mut self.sets[h as usize];
        if let Some(i) = s.iter().position(|&x| x == sec) { let v = s.remove(i); s.push(v); return true; }
        if s.len() == self.ways { s.remove(0); } s.push(sec); false
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let np = net.pats.len(); let ts = net.pats[0].len(); assert_eq!(ts, 6);
    let nsearch: usize = a.get(4).and_then(|v| v.parse().ok()).unwrap_or(4000);
    let raw = std::fs::read(&a[3]).unwrap(); let d: Vec<u64> = raw.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let t = Tables::new();
    let key = |x: u64| -> u64 { let mut v = 0u64; for c in [5u32, 6, 9, 10] { v = (v << 4) | ((x >> (4 * c)) & 0xF); } v };
    // requests: the leaf list of each dumped request in the card's order
    let mut reqs: Vec<Vec<u64>> = vec![]; let mut i = 0; let mut nodes = 0usize;
    while i < d.len() { let n = d[i] as usize; i += 1; let part = &d[i..i + n]; i += n; nodes += n;
        let mut seen: HashMap<u64, ()> = HashMap::new(); let mut leaves = vec![];
        for &nd in part { if count_empty(nd) == 0 { continue; } let sp = t.spawned(nd);
            for c in 0..16 { if (nd >> (4 * c)) & 0xF != 0 { continue; }
                for tile in [1u64, 2] { let (bs, _) = t.mv4(&sp, c, tile); let b = nd | tile << (4 * c);
                    for &x in &bs { if x != b && seen.insert(x, ()).is_none() { leaves.push(x); } } } } }
        leaves.sort_by_key(|&x| key(x)); reqs.push(leaves); }   // stable: inside a bucket the order of the insert
    let tot: usize = reqs.iter().map(|r| r.len()).sum();
    println!("{} requests, {} nodes, {} distinct leaves ({:.0} a request, {:.1} a node)", reqs.len(), nodes, tot, tot as f64 / reqs.len() as f64, tot as f64 / nodes as f64);
    // the raw 24-bit index of every (leaf, symmetry, tuple), with its table base, once
    let base_of = |x: u64| net.stage_base(x) as u64;
    // a layout: per tuple, the index bits that form the offset in the sector (removed from the index; the others keep
    // their order above them). Removing bits in falling order keeps the positions of the lower ones valid.
    let squeeze = |idx: u64, rm: &[u32]| -> u64 { let mut v: Vec<u32> = rm.to_vec(); v.sort_unstable_by(|a, b| b.cmp(a));
        let mut x = idx; for b in v { x = (x & ((1u64 << b) - 1)) | ((x >> (b + 1)) << b); } x };
    let rawidx = |x: u64, p: usize| -> u64 { let mut v = 0u64; for (j, &c) in net.pats[p].iter().enumerate() { v |= ((x >> (4 * c)) & 0xF) << (4 * j); } v };
    // every warp: its 32 (table base, 8 symmetries); the index of a load is computed when it is read
    let mut ws: Vec<Vec<(u64, [u64; 8])>> = vec![]; let mut wleaves = 0usize;
    for r in &reqs { for w in r.chunks(32) { wleaves += w.len(); ws.push(w.iter().map(|&x| (base_of(x), syms(x))).collect()); } }
    let nw = ws.len();
    // distinct keys of tuple p over the loads of the first `limit` warps, with bits rm removed
    let count_p = |p: usize, rm: &[u32], limit: usize| -> usize { let mut tot = 0usize; let mut v: Vec<u64> = Vec::with_capacity(32);
        for w in ws.iter().take(limit) { for k in 0..8 { v.clear(); v.extend(w.iter().map(|(b, s)| (b << 21) ^ squeeze(rawidx(s[k], p), rm))); v.sort_unstable(); v.dedup(); tot += v.len(); } } tot };
    // all tuples, in the kernel's order (warp, symmetry, tuple), through the L2 model
    let eval = |off: &[Vec<u32>]| -> (f64, f64) {
        let mut c = L2::new(32 << 20, 16); let (mut secs, mut miss, mut loads) = (0usize, 0usize, 0usize); let mut v: Vec<u64> = Vec::with_capacity(32);
        for w in &ws { for k in 0..8 { for p in 0..np { v.clear();
            v.extend(w.iter().map(|(b, s)| (b + ((p as u64) << net.sh)) / 8 + squeeze(rawidx(s[k], p), &off[p]))); v.sort_unstable(); v.dedup();
            secs += v.len(); loads += 1; for &s in &v { if !c.touch(s) { miss += 1; } } } } }
        (secs as f64 / loads as f64, miss as f64 / wleaves as f64) };
    // tuple-major (coordinator 2026-11-23): one warp reads one tuple for 32 (leaf, symmetry) items sorted by that tuple's
    // table address, one sort per tuple and request. L2 requests per leaf against the live 21.3, and the same with a
    // bucket sort on the top B bits of the address only (inside a bucket the live order), as a cheaper card sort.
    if a.get(5).map_or(false, |v| v == "tmajor") {
        for bits in [0u32, 8, 12, 16, 20] {
            let (mut secs, mut leaves) = (0usize, 0usize); let mut v: Vec<u64> = Vec::with_capacity(32);
            for r in &reqs { leaves += r.len();
                let sy: Vec<(u64, [u64; 8])> = r.iter().map(|&x| (base_of(x), syms(x))).collect();
                for p in 0..np { let mut it: Vec<u64> = Vec::with_capacity(8 * r.len());
                    for k in 0..8 { for (b, s) in &sy { it.push(b + ((p as u64) << net.sh) + rawidx(s[k], p)); } }   // live order: symmetry, then leaf
                    if bits == 0 { it.sort_unstable(); } else { let sh = 24 - bits; it.sort_by_key(|&x| (x >> 24, (x & 0xFF_FFFF) >> sh)); }
                    for w in it.chunks(32) { v.clear(); v.extend(w.iter().map(|&x| x >> 3)); v.sort_unstable(); v.dedup(); secs += v.len(); } } }
            println!("tuple-major, sort {}: {:.2} L2 requests a leaf (live 21.3)", if bits == 0 { "full".to_string() } else { format!("top {bits} index bits") }, secs as f64 / leaves as f64); }
        return; }
    // the floor of any layout: distinct weights per warp load (lanes that read the same weight share it in every layout)
    if a.get(5).map_or(false, |v| v == "entries") {
        let e: usize = (0..np).map(|p| count_p(p, &[], nw)).sum(); let s3: usize = (0..np).map(|p| count_p(p, &[0, 1, 2], nw)).sum();
        println!("distinct weights per warp load {:.3}, live sectors per warp load {:.3}", e as f64 / (nw * 8 * np) as f64, s3 as f64 / (nw * 8 * np) as f64); return; }
    let live: Vec<Vec<u32>> = vec![vec![0, 1, 2]; np];
    let (s0, m0) = eval(&live);
    println!("{nw} warps; live          {s0:.3} sectors per warp load ({:.1} a leaf), {m0:.3} L2 misses a leaf", s0 * 2.0);
    // skew of the live layout: L2 requests per sector, by table and by the hottest sectors
    { let mut cnt: HashMap<u64, u32> = HashMap::new(); let mut bytab = vec![0usize; net.stages]; let mut v: Vec<u64> = Vec::with_capacity(32); let mut req = 0usize;
        for w in &ws { for k in 0..8 { for p in 0..np { v.clear();
            v.extend(w.iter().map(|(b, s)| (b + ((p as u64) << net.sh)) / 8 + (rawidx(s[k], p) >> 3))); v.sort_unstable(); v.dedup();
            for &x in &v { *cnt.entry(x).or_insert(0) += 1; req += 1; bytab[((x * 8) as usize) / (np << net.sh)] += 1; } } } }
        let mut c: Vec<(u32, u64)> = cnt.iter().map(|(&k, &n)| (n, k)).collect(); c.sort_unstable_by(|a, b| b.cmp(a));
        println!("skew: {req} L2 requests on {} distinct sectors ({} MiB touched of {} MiB)", c.len(), c.len() >> 15, net.stages * np * (1 << net.sh) * 4 >> 20);
        println!("  requests by table: {}", bytab.iter().enumerate().filter(|(_, &n)| n > 0).map(|(t, &n)| format!("{t}:{:.1}%", 100.0 * n as f64 / req as f64)).collect::<Vec<_>>().join(" "));
        let mut acc = 0usize; let mut mark = [1usize, 2, 4, 8, 16, 22, 32].iter().peekable(); let mut line = String::new();
        for (i, &(n, _)) in c.iter().enumerate() { acc += n as usize; if let Some(&&m) = mark.peek() { if i + 1 == m << 15 { line += &format!(" {m} MiB {:.1}%", 100.0 * acc as f64 / req as f64); mark.next(); } } }
        println!("  share of requests in the hottest:{line}");
        for pin in [8usize, 16, 22] { let hot: std::collections::HashSet<u64> = c.iter().take(pin << 15).map(|&(_, k)| k).collect();
            let mut l2 = L2::new((32 - pin) << 20, 16); let mut miss = 0usize;
            for w in &ws { for k in 0..8 { for p in 0..np { v.clear();
                v.extend(w.iter().map(|(b, s)| (b + ((p as u64) << net.sh)) / 8 + (rawidx(s[k], p) >> 3))); v.sort_unstable(); v.dedup();
                for &x in &v { if !hot.contains(&x) && !l2.touch(x) { miss += 1; } } } } }
            println!("  pin the hottest {pin} MiB (chosen on the same data: an upper bound), LRU {} MiB: {:.3} L2 misses a leaf against {m0:.3}", 32 - pin, miss as f64 / wleaves as f64); } }
    for c in 1..6u32 { let off: Vec<Vec<u32>> = vec![vec![4 * c, 4 * c + 1, 4 * c + 2]; np]; let (s, m) = eval(&off);
        println!("low 3 bits of tuple cell {c}: {s:.3} sectors per warp load, {m:.3} L2 misses a leaf"); }
    // greedy per tuple: remove 1, then 2, then 3 bits, each time the bit that leaves the fewest distinct keys
    let mut best = live.clone(); let lim = nsearch;
    for p in 0..np { let mut ch: Vec<u32> = vec![];
        for _ in 0..3 { let mut bb = (usize::MAX, 0u32);
            for b in 0..24u32 { if ch.contains(&b) { continue; } let mut c3 = ch.clone(); c3.push(b); let n = count_p(p, &c3, lim); if n < bb.0 { bb = (n, b); } }
            ch.push(bb.1); }
        println!("tuple {p} ({}): offset bits {:?} (live {} against {} distinct sectors on the sample)", net.pats[p].iter().map(|c| format!("{c:x}")).collect::<String>(), ch,
            count_p(p, &[0, 1, 2], lim), count_p(p, &ch, lim));
        best[p] = ch; }
    let (s1, m1) = eval(&best);
    println!("greedy bits   {s1:.3} sectors per warp load ({:.1} a leaf), {m1:.3} L2 misses a leaf; ratios to live {:.3} and {:.3}", s1 * 2.0, s1 / s0, m1 / m0);
}
