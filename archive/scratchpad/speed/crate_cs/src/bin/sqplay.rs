//! Does the squeeze table help the player? Plays every game twice from the same seed: the network alone at PLY,
//! and the network at PLY with the table deciding every move whose board is inside the table.
//! sqplay WEIGHTS NET TABLE TOP GAMES SEED PLY
use g2048::{board::*, net::Net, search::Search, sq::*};
use rayon::prelude::*;
use std::io::Read;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let top: u64 = a[4].parse().unwrap(); let games: u64 = a[5].parse().unwrap(); let seed: u64 = a[6].parse().unwrap(); let ply: u32 = a[7].parse().unwrap();
    let n = ((top - 5) as usize).pow(10);
    let mut store = vec![0.0f32; n];
    { let bytes = unsafe { std::slice::from_raw_parts_mut(store.as_mut_ptr() as *mut u8, n * 4) }; std::fs::File::open(&a[3]).unwrap().read_exact(bytes).unwrap(); }
    let sq = Sq::new(top, store.as_mut_ptr(), &t, Some(&net));
    // per game: (plain wins, table wins, table moves, table moves that differ from the plain choice, sum of table value - 1-ply network value, entered)
    let res: Vec<(bool, bool, u32, u32, f64, bool, bool)> = (0..games).into_par_iter().map(|g| {
        let s = Search::new(&net, &t);
        let mut out = (false, false, 0u32, 0u32, 0.0f64, false, false);
        for arm in 0..2 {
            Search::clear_cache();
            let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng); let mut won = false;
            loop {
                let mut x = None;
                if arm == 1 { if let Some(y) = sq.orient(b) {
                    let (w, d, _) = sq.best(y);
                    if d == 4 { break; }
                    let z = t.mv(y, d).0;
                    let plain = s.choose(y, ply).map(|c| c.0);
                    let v1 = (0..4).filter_map(|d| { let (q, r) = t.mv(y, d); if q != y { Some(r as f32 + net.v(q)) } else { None } }).fold(f32::MIN, f32::max);
                    out.2 += 1; if plain != Some(z) { out.3 += 1; } out.4 += (w - v1) as f64; out.5 = true;
                    x = Some(z);
                } }
                if x.is_none() { x = s.choose(b, ply).map(|c| c.0); }
                let Some(x) = x else { break };
                if max_exp(x) >= 15 { won = true; break; }
                b = spawn(x, &mut rng);
            }
            if arm == 0 { out.0 = won; out.6 = max_exp(b) >= 14 || won; } else { out.1 = won; }
        }
        out
    }).collect();
    let n = res.len() as f64; let pa = res.iter().filter(|r| r.0).count(); let pb = res.iter().filter(|r| r.1).count();
    let lost = res.iter().filter(|r| r.0 && !r.1).count(); let gained = res.iter().filter(|r| !r.0 && r.1).count();
    let (k, m) = (lost.min(gained) as u64, (lost + gained) as u64);
    let mut p = 0.0f64; let mut c = 1.0f64; for j in 0..=k { p += c; c = c * (m - j) as f64 / (j + 1) as f64; } let p = (2.0 * p / 2f64.powi(m as i32)).min(1.0);
    println!("{games} games at {ply}-ply: network alone {:.2}% at 32768, with the table {:.2}% (lost {lost}, gained {gained}, sign test p = {p:.4})", pa as f64 / n * 100.0, pb as f64 / n * 100.0);
    let ent: Vec<&(bool, bool, u32, u32, f64, bool, bool)> = res.iter().filter(|r| r.5).collect();
    let tm: u64 = ent.iter().map(|r| r.2 as u64).sum();
    println!("games that enter the table: {:.1}% (of them: {:.1}% reach 32768 with the table; all games reaching 16384 alone: {:.1}%)", ent.len() as f64 / n * 100.0,
        ent.iter().filter(|r| r.1).count() as f64 / ent.len().max(1) as f64 * 100.0, res.iter().filter(|r| r.6).count() as f64 / n * 100.0);
    println!("table moves per entering game: {:.0}; table move differs from the {ply}-ply move: {:.1}%; mean (table value - 1-ply network value): {:.0}",
        tm as f64 / ent.len().max(1) as f64, ent.iter().map(|r| r.3 as u64).sum::<u64>() as f64 / tm.max(1) as f64 * 100.0, ent.iter().map(|r| r.4).sum::<f64>() / tm.max(1) as f64);
}
