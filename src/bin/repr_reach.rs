// repr_reach (data agent, 2026-11-23, coordinator: "what would it take to hold only the part of free12-2k our games reach?")
// Census of the boards our games visit in the record's large-tile stages, in the record's masked form.
//
//   repr_reach L TRACE...     every board to move in the --trace files (u64 boards, a zero word after each game) that has
//                             exactly L tiles of 2048 and up, those tiles masked to one code (15, the record's 0xF) and
//                             the board folded over the 8 symmetries; L = 4 is the free12-2k stage (30720 to 32767),
//                             L = 3 the 4442f-2k stage (28672 to 30719 and 14336 to 16383)
//
// Prints the visits, the distinct masked boards, the share of visits the most frequent N boards cover, the boards seen
// once, and the distinct count after each quarter of the games (the growth that says whether the reached set saturates).
use g2048::net::syms;
use std::collections::HashMap;

fn mask(b: u64) -> (u64, usize) { let mut o = 0u64; let mut l = 0; for i in 0..16 { let e = (b >> (4 * i)) & 15; let e2 = if e >= 11 { l += 1; 15 } else { e }; o |= e2 << (4 * i); } (o, l) }

fn main() {
    let a: Vec<String> = std::env::args().collect(); let want: usize = a[1].parse().unwrap();
    let mut games: Vec<Vec<u64>> = vec![];
    for f in &a[2..] { let raw = std::fs::read(f).unwrap(); let mut g = vec![];
        for c in raw.chunks_exact(8) { let b = u64::from_le_bytes(c.try_into().unwrap()); if b == 0 { if !g.is_empty() { games.push(std::mem::take(&mut g)); } } else { g.push(b); } } }
    let ng = games.len(); let mut cnt: HashMap<u64, u32> = HashMap::new(); let mut visits = 0u64; let mut growth = vec![];
    let mut games_in = 0usize;
    for (k, g) in games.iter().enumerate() {
        let mut any = false;
        for &b in g { let (m, l) = mask(b); if l != want { continue; } any = true; visits += 1; let c = syms(m).into_iter().min().unwrap(); *cnt.entry(c).or_insert(0) += 1; }
        if any { games_in += 1; }
        if (k + 1) * 4 % ng < 4 && k + 1 >= ng / 4 { growth.push((k + 1, cnt.len())); }
    }
    let mut f: Vec<u32> = cnt.values().copied().collect(); f.sort_unstable_by(|x, y| y.cmp(x));
    let once = f.iter().filter(|&&x| x == 1).count();
    println!("{ng} games, {games_in} reach the stage; L = {want}: {visits} visits, {} distinct masked boards, {once} seen once ({:.3})", cnt.len(), once as f64 / cnt.len().max(1) as f64);
    let mut acc = 0u64; let mut marks = vec![0.5, 0.9, 0.99, 0.999]; let mut out = vec![];
    for (i, &x) in f.iter().enumerate() { acc += x as u64; while !marks.is_empty() && acc as f64 >= marks[0] * visits as f64 { out.push(format!("{:.1}% of visits in the top {}", marks[0] * 100.0, i + 1)); marks.remove(0); } }
    println!("coverage: {}", out.join(", "));
    println!("growth (games, distinct): {:?}", growth);
}
