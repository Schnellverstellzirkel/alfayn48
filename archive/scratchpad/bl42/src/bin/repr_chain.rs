// repr_chain (data agent, 2026-11-24, coordinator: "what representation would let a model hold the 1024, 512 and 256 free
// at a size we can afford?"). Census of where our games put those tiles after 31744, absolute and relative.
//
//   repr_chain TRACE...   every board to move with the four blocks (16384 8192 4096 2048) and a 1024, folded over the 8
//                         symmetries so the blocks read smallest (the record's orientation rule), then: the cells of the
//                         1024, 512 and 256 (each the single tile of that value, else "none" or "two"), counted as an
//                         absolute triple and as a relative shape (the 512 as a step from the 1024, the 256 as a step from
//                         the 512, steps in rows and columns); the coverage curve of each
use g2048::net::syms;
use std::collections::HashMap;

fn cells_of(b: u64, e: u64) -> Vec<usize> { (0..16).filter(|&i| (b >> (4 * i)) & 15 == e).collect() }
fn fold(b: u64) -> u64 { // the symmetry whose masked image (tiles under 1024 cleared) is smallest, ties by the full board
    syms(b).into_iter().min_by_key(|&x| { let mut m = 0u64; for i in 0..16 { let e = (x >> (4 * i)) & 15; if e >= 10 { m |= e << (4 * i); } } (m, x) }).unwrap() }
fn cover(name: &str, c: &HashMap<String, u64>, tot: u64) {
    let mut f: Vec<(&String, &u64)> = c.iter().collect(); f.sort_by(|a, b| b.1.cmp(a.1));
    let mut acc = 0u64; let mut marks = vec![0.5, 0.9, 0.99]; let mut out = vec![];
    for (i, (_, &x)) in f.iter().enumerate() { acc += x; while !marks.is_empty() && acc as f64 >= marks[0] * tot as f64 { out.push(format!("{:.0}% in {}", marks[0] * 100.0, i + 1)); marks.remove(0); } }
    println!("{name}: {} distinct; {}; top: {}", c.len(), out.join(", "), f.iter().take(8).map(|(k, v)| format!("{k} {:.3}", **v as f64 / tot as f64)).collect::<Vec<_>>().join(" | "));
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (mut abs3, mut rel, mut blocks): (HashMap<String, u64>, HashMap<String, u64>, HashMap<String, u64>) = Default::default();
    let mut tot = 0u64;
    for f in &a[1..] { let raw = std::fs::read(f).unwrap();
        for c in raw.chunks_exact(8) { let b0 = u64::from_le_bytes(c.try_into().unwrap()); if b0 == 0 { continue; }
            let big: Vec<u64> = (11..=14).map(|e| cells_of(b0, e).len() as u64).collect(); if big != vec![1, 1, 1, 1] || cells_of(b0, 10).is_empty() { continue; }
            let b = fold(b0); tot += 1;
            let pos = |e: u64| -> Option<usize> { let v = cells_of(b, e); if v.len() == 1 { Some(v[0]) } else { None } };
            let tag = |e: u64| -> String { let v = cells_of(b, e); match v.len() { 0 => "-".into(), 1 => v[0].to_string(), _ => "2".into() } };
            *blocks.entry((11..=14).rev().map(|e| cells_of(b, e)[0].to_string()).collect::<Vec<_>>().join(",")).or_insert(0) += 1;
            *abs3.entry(format!("{}/{}/{}", tag(10), tag(9), tag(8))).or_insert(0) += 1;
            let step = |p: Option<usize>, q: Option<usize>| -> String { match (p, q) { (Some(p), Some(q)) => format!("({},{})", q as i32 / 4 - p as i32 / 4, q as i32 % 4 - p as i32 % 4), _ => "-".into() } };
            *rel.entry(format!("{} {}", step(pos(10), pos(9)), step(pos(9), pos(8)))).or_insert(0) += 1;
        } }
    println!("{tot} boards with the four blocks and a 1024");
    cover("block cells (16384,8192,4096,2048)", &blocks, tot);
    cover("absolute cells of 1024/512/256", &abs3, tot);
    cover("relative shape (512 from 1024, 256 from 512)", &rel, tot);
}
