//! repr_zprobe (data agent, 2026-11-21): replay of the masked-table lookups of THE player on the boards of a trace,
//! with the reader of blkl (ZLayer::read) and the reader of src/repr_zread.rs, mask for mask.
//!   repr_zprobe TRACE MAXBOARDS ROUNDS [--rel DIR] DIR...   (the --umask tables in the order of player.conf)
//! The boards to move are the even words of each game of a --tracex trace. For each board the tables are asked in
//! order until one has a mask (as luck does), then the relabelled table (rel3, tile sum 16384 and a 16384 on the board).
//! Prints lookups, mask reads, decoded chunks, the time of both readers (rounds alternate), and LRU hit rates of a
//! cache of decoded chunks.
use g2048::{repr_zdict, repr_zread};
use g2048::blkl::ZLayer;
use g2048::blku::{rel3, tile_sum, UMask};
use std::collections::{BTreeMap, HashMap};

struct Lru { cap: usize, t: u64, m: HashMap<(u32, u32, u32, u32), u64>, o: BTreeMap<u64, (u32, u32, u32, u32)>, hit: u64, n: u64 }
impl Lru { fn new(cap: usize) -> Lru { Lru { cap, t: 0, m: HashMap::new(), o: BTreeMap::new(), hit: 0, n: 0 } }
    fn touch(&mut self, k: (u32, u32, u32, u32)) { self.t += 1; self.n += 1;
        if let Some(s) = self.m.insert(k, self.t) { self.o.remove(&s); self.hit += 1; } self.o.insert(self.t, k);
        if self.m.len() > self.cap { let (&s, &k2) = self.o.iter().next().unwrap(); self.o.remove(&s); self.m.remove(&k2); } } }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (trace, maxb, rounds) = (&a[1], a[2].parse::<usize>().unwrap(), a[3].parse::<usize>().unwrap());
    let mut dirs: Vec<String> = Vec::new(); let mut rel: Option<String> = None; let mut i = 4;
    while i < a.len() { if a[i] == "--rel" { rel = Some(a[i + 1].clone()); i += 2; } else { dirs.push(a[i].clone()); i += 1; } }
    let t0 = std::time::Instant::now();
    let mut all = dirs.clone(); if let Some(r) = &rel { all.push(r.clone()); }
    let ums: Vec<UMask> = all.iter().map(|d| UMask::open(d)).collect();
    eprintln!("repr_zprobe: {} tables open in {:.1} s", ums.len(), t0.elapsed().as_secs_f64());
    // boards to move: even words of each game
    let raw: Vec<u64> = std::fs::read(trace).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let mut boards = Vec::new(); let mut k = 0usize;
    for &w in &raw { if w == 0 { k = 0; continue; } if k % 2 == 0 { boards.push(w); } k += 1; if boards.len() >= maxb { break; } }
    // the lookups: (table, family, layer, state index), in the player's order
    let mut look: Vec<(usize, usize, usize, usize)> = Vec::new();
    let mut lref: HashMap<(usize, usize, usize), Option<ZLayer>> = HashMap::new();
    let nrel = if rel.is_some() { 1 } else { 0 }; let nu = ums.len() - nrel;
    let mut stops = vec![0u64; ums.len() + 1];
    for &b in &boards {
        let mut done = false;
        let mut ask = |ti: usize, bb: u64, look: &mut Vec<(usize, usize, usize, usize)>, lref: &mut HashMap<(usize, usize, usize), Option<ZLayer>>| -> bool {
            let um = &ums[ti]; let Some((_, f, h, j, c, _)) = um.t.locate(bb) else { return false };
            let z = lref.entry((ti, f, h)).or_insert_with(|| ZLayer::open(&format!("{}/F{f}", all[ti]), h)); let Some(z) = z.as_ref() else { return false };
            let fam = &um.t.fams[f]; let idx = fam.x.rank(h, c) * fam.nl + j; look.push((ti, f, h, idx)); z.read(idx) != 0 };
        for ti in 0..nu { if ask(ti, b, &mut look, &mut lref) { stops[ti] += 1; done = true; break; } }
        if !done && nrel == 1 && tile_sum(b) >= 16384 && (0..16).any(|q| (b >> (4 * q)) & 15 >= 14) { if let Some(b3) = rel3(b) { if ask(nu, b3, &mut look, &mut lref) { stops[nu] += 1; done = true; } } }
        if !done { stops[ums.len()] += 1; }
    }
    eprintln!("repr_zprobe: {} boards, {} lookups ({:.2} per board), stops per table {:?}, {} layers touched", boards.len(), look.len(), look.len() as f64 / boards.len() as f64, stops, lref.len());
    // the fast reader on the same layers
    let mut fz: HashMap<(usize, usize, usize), repr_zread::FastZ> = HashMap::new();
    for &(ti, f, h, _) in &look { fz.entry((ti, f, h)).or_insert_with(|| repr_zread::FastZ::open(&format!("{}/F{f}", all[ti]), h, true).unwrap()); }
    // masks equal, and the work per lookup
    let (mut nz, mut diff) = (0u64, 0u64); let mut ref_masks = Vec::with_capacity(look.len());
    for &(ti, f, h, idx) in &look { let m1 = lref[&(ti, f, h)].as_ref().unwrap().read(idx); let m2 = fz[&(ti, f, h)].read(idx); ref_masks.push(m1); nz += (m1 != 0) as u64; diff += (m1 != m2) as u64; }
    println!("repr_zprobe: {} lookups, {} with a mask, {} masks differ between the readers", look.len(), nz, diff);
    assert_eq!(diff, 0, "the fast reader differs");
    // chunks decoded per lookup, and an LRU of decoded chunks
    let mut lrus: Vec<Lru> = [64usize, 1024, 16384, 65536].iter().map(|&c| Lru::new(c)).collect(); let mut dec = 0u64;
    for (q, &(ti, f, h, idx)) in look.iter().enumerate() { let (cb, cm) = fz[&(ti, f, h)].chunks_of(idx, ref_masks[q] != 0);
        let kb = (ti as u32, f as u32, h as u32, cb as u32); dec += 1; for l in lrus.iter_mut() { l.touch(kb); }
        if cm != usize::MAX { dec += 1; let km = (ti as u32 | 0x8000_0000, f as u32, h as u32, cm as u32); for l in lrus.iter_mut() { l.touch(km); } } }
    println!("repr_zprobe: {} chunks decoded ({:.2} per lookup, 16 KB each); LRU hit rates: {}", dec, dec as f64 / look.len() as f64,
        lrus.iter().map(|l| format!("{} chunks {:.1}%", l.cap, 100.0 * l.hit as f64 / l.n as f64)).collect::<Vec<_>>().join(", "));
    // time: rounds alternate the two readers (the page cache is warm after the first pass above)
    let mut cs = 0u64;
    for r in 0..rounds {
        let t1 = std::time::Instant::now(); for &(ti, f, h, idx) in &look { cs += lref[&(ti, f, h)].as_ref().unwrap().read(idx) as u64; } let tr = t1.elapsed().as_secs_f64();
        let t2 = std::time::Instant::now(); for &(ti, f, h, idx) in &look { cs += fz[&(ti, f, h)].read(idx) as u64; } let tf = t2.elapsed().as_secs_f64();
        println!("round {r}: blkl ZLayer::read {:.3} s ({:.2} us per lookup), repr_zread {:.3} s ({:.2} us), ratio {:.2}", tr, 1e6 * tr / look.len() as f64, tf, 1e6 * tf / look.len() as f64, tr / tf);
    }
    println!("checksum {cs}");
}
