// techniques agent D, 2026-11-20: exact survival (g2048::survive::survival) of every legal move of a board to move, for several horizons.
// In: lines "ID TAG BOARD AFTER" (hex boards; AFTER = the afterstate the player chose). Out: per line and horizon n:
// "ID TAG n best played nlegal micros" where best = max over legal moves, played = survival of the chosen move.
use g2048::board::Tables;
use g2048::survive::survival;
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ns: Vec<u32> = a[2].split(',').map(|x| x.parse().unwrap()).collect();
    let lines: Vec<String> = std::fs::read_to_string(&a[1]).unwrap().lines().filter(|l| !l.starts_with('#')).map(|l| l.to_string()).collect();
    let t = Tables::new();
    let out: Vec<String> = lines.par_iter().map(|l| {
        let w: Vec<&str> = l.split_whitespace().collect();
        let b = u64::from_str_radix(w[2], 16).unwrap(); let x = u64::from_str_radix(w[3], 16).unwrap();
        let mut s = String::new();
        for &n in &ns {
            let t0 = std::time::Instant::now();
            let (mut best, mut played, mut nl) = (0f32, -1f32, 0);
            for d in 0..4 { let (y, _) = t.mv(b, d); if y == b { continue; } nl += 1; let v = survival(&t, y, n); if v > best { best = v; } if y == x { played = v; } }
            s += &format!("{} {} {} {:.6} {:.6} {} {}\n", w[0], w[1], n, best, played, nl, t0.elapsed().as_micros());
        }
        s }).collect();
    for s in out { print!("{s}"); }
}
