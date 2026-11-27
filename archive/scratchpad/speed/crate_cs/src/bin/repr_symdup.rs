// repr_symdup (data agent, 2026-11-23): inside one search request, how many leaves are images of each other under the
// 8 board symmetries? A value kernel that evaluates one board per orbit would save that share of its work.
use g2048::board::{count_empty, Tables};
use g2048::net::syms;
use std::collections::HashSet;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let raw = std::fs::read(&a[1]).unwrap(); let d: Vec<u64> = raw.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let t = Tables::new(); let mut i = 0; let (mut tl, mut tc) = (0usize, 0usize);
    while i < d.len() { let n = d[i] as usize; i += 1; let part = &d[i..i + n]; i += n;
        let mut leaves: HashSet<u64> = HashSet::new();
        for &nd in part { if count_empty(nd) == 0 { continue; } let sp = t.spawned(nd);
            for c in 0..16 { if (nd >> (4 * c)) & 0xF != 0 { continue; }
                for tile in [1u64, 2] { let (bs, _) = t.mv4(&sp, c, tile); let b = nd | tile << (4 * c); for &x in &bs { if x != b { leaves.insert(x); } } } } }
        let canon: HashSet<u64> = leaves.iter().map(|&x| syms(x).into_iter().min().unwrap()).collect();
        println!("request: {} leaves, {} orbits ({:.4})", leaves.len(), canon.len(), canon.len() as f64 / leaves.len() as f64);
        tl += leaves.len(); tc += canon.len(); }
    println!("all: {tl} leaves, {tc} orbits ({:.4})", tc as f64 / tl as f64);
}
