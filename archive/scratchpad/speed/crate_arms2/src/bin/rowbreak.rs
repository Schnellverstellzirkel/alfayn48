//! How often does a game move its frozen row, and what does it cost? (MATH.md, Lemma 27)
//! A home row is an edge line that holds the four largest tiles of the board, all different.
//! A break is a move that changes the cells of the home row while the four largest tiles stay the same tiles.
//! rowbreak WEIGHTS NET GAMES SEED PLY [MINROW] [RULE]
//! MINROW = count only home rows whose smallest tile is at least 2^MINROW
//! RULE (1-ply only) = never break a home row whose smallest tile is at least 2^RULE while another move is legal
use g2048::{board::*, net::Net, search::Search};
use rayon::prelude::*;
const LINES: [[usize; 4]; 4] = [[0, 1, 2, 3], [12, 13, 14, 15], [0, 4, 8, 12], [3, 7, 11, 15]];
fn ex(b: u64, c: usize) -> u64 { (b >> (4 * c)) & 0xF }
fn home(b: u64) -> Option<(usize, [u64; 4])> {
    for (li, l) in LINES.iter().enumerate() {
        let v = [ex(b, l[0]), ex(b, l[1]), ex(b, l[2]), ex(b, l[3])];
        let mn = *v.iter().min().unwrap();
        if mn == 0 || (0..4).any(|i| (0..i).any(|j| v[i] == v[j])) { continue; }
        if (0..16).all(|c| l.contains(&c) || ex(b, c) < mn) { return Some((li, v)); }
    }
    None
}
fn top4(b: u64) -> [u64; 4] { let mut v: Vec<u64> = (0..16).map(|c| ex(b, c)).collect(); v.sort_by(|a, b| b.cmp(a)); [v[0], v[1], v[2], v[3]] }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let games: u64 = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap(); let ply: u32 = a[5].parse().unwrap(); let minrow: u64 = a.get(6).map_or(1, |x| x.parse().unwrap()); let rule: Option<u64> = a.get(7).map(|x| x.parse().unwrap());
    // per game: won, in the 16384 band: moves, moves with a home row, forced breaks, chosen breaks, restored breaks, moves from the last break to the end
    let res: Vec<(bool, bool, [u32; 6])> = (0..games).into_par_iter().map(|g| {
        Search::clear_cache();
        let s = Search::new(&net, &t); let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng);
        let mut c = [0u32; 6]; let mut won = false; let mut pending: Vec<(u32, usize, [u64; 4])> = vec![]; let mut last = 0u32;
        loop {
            let x = match rule {
                None => match s.choose(b, ply) { Some((x, _, _)) => x, None => break },
                Some(rl) => {
                    let hb = home(b).filter(|h| *h.1.iter().min().unwrap() >= rl);
                    let mut best: Option<(f32, u64, bool)> = None;
                    for d in 0..4 { let (y, r) = t.mv(b, d); if y == b { continue; }
                        let brk = hb.map_or(false, |(li, v)| { let l = LINES[li]; [ex(y, l[0]), ex(y, l[1]), ex(y, l[2]), ex(y, l[3])] != v && top4(y) == top4(b) });
                        let val = r as f32 + net.v(y);
                        // a move that keeps the row beats a move that breaks it; inside each class the network decides
                        if best.map_or(true, |(bv, _, bb)| (bb && !brk) || (bb == brk && val > bv)) { best = Some((val, y, brk)); } }
                    match best { Some((_, y, _)) => y, None => break }
                }
            };
            if max_exp(x) >= 15 { won = true; break; }
            if max_exp(b) == 14 {
                c[0] += 1;
                if let Some((li, v)) = home(b).filter(|h| *h.1.iter().min().unwrap() >= minrow) {
                    c[1] += 1;
                    let l = LINES[li];
                    let nv = [ex(x, l[0]), ex(x, l[1]), ex(x, l[2]), ex(x, l[3])];
                    if nv != v && top4(x) == top4(b) {
                        let legal = (0..4).filter(|&d| t.mv(b, d).0 != b).count();
                        if legal == 1 { c[2] += 1; } else { c[3] += 1; }
                        pending.push((c[0], li, v)); last = c[0];
                    }
                }
            }
            b = spawn(x, &mut rng);
            if !pending.is_empty() { let h = home(b); pending.retain(|&(m, li, v)| { if h == Some((li, v)) { c[4] += 1; false } else { c[0] < m + 8 } }); }
        }
        c[5] = if last > 0 { c[0] - last } else { 0 };
        (won, c[1] > 0, c)
    }).collect();
    let band: Vec<&(bool, bool, [u32; 6])> = res.iter().filter(|r| r.1).collect();
    let n = band.len() as f64;
    let sum = |i: usize| band.iter().map(|r| r.2[i] as f64).sum::<f64>();
    println!("{games} games at {ply}-ply, home rows with smallest tile at least {}: {} games have one with 16384 on the board, {:.1}% of those reach 32768", 1u64 << minrow, band.len(), band.iter().filter(|r| r.0).count() as f64 / n * 100.0);
    println!("in the 16384 band: {:.0} moves per game, a home row on {:.1}% of them", sum(0) / n, sum(1) / sum(0) * 100.0);
    println!("breaks per game {:.2} (forced {:.2}, chosen {:.2}), restored within 8 moves {:.1}%", (sum(2) + sum(3)) / n, sum(2) / n, sum(3) / n, sum(4) / (sum(2) + sum(3)) * 100.0);
    for (name, f) in [("breaks", Box::new(|r: &[u32; 6]| r[2] + r[3]) as Box<dyn Fn(&[u32; 6]) -> u32>), ("forced breaks", Box::new(|r: &[u32; 6]| r[2])), ("breaks not restored", Box::new(|r: &[u32; 6]| r[2] + r[3] - r[4]))] {
        print!("P(32768) by {name}:");
        for k in 0..=4u32 { let v: Vec<&&(bool, bool, [u32; 6])> = band.iter().filter(|r| { let x = f(&r.2); if k == 4 { x >= 4 } else { x == k } }).collect();
            print!("  {}{}: {:.1}% of {}", k, if k == 4 { "+" } else { "" }, v.iter().filter(|r| r.0).count() as f64 / v.len().max(1) as f64 * 100.0, v.len()); }
        println!();
    }
    let lost: Vec<&&(bool, bool, [u32; 6])> = band.iter().filter(|r| !r.0).collect();
    let mut d: Vec<u32> = lost.iter().filter(|r| r.2[2] + r.2[3] > 0).map(|r| r.2[5]).collect(); d.sort();
    println!("lost games: {} of {} had a break; moves from the last break to the death: median {}, 25th {}, 75th {}", d.len(), lost.len(), d[d.len() / 2], d[d.len() / 4], d[3 * d.len() / 4]);
}
