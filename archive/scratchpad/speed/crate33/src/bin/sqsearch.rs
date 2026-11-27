//! Search with exact table leaves. Three players on the same seeds:
//!   A  the network with PLY search
//!   B  the table decides inside the table, the network with PLY search elsewhere (as sqplay)
//!   C  PLY search everywhere, where every afterstate inside the table takes its exact table value
//! sqsearch WEIGHTS NET TABLE TOP GAMES SEED PLY [arms, default abc] [--gpu] [--pool FILE]
//!   --gpu: the last chance layer of the searches is evaluated on the GPU (same moves)
//!   --pool FILE: game g starts from board g of FILE (u64 boards, for example the arrival boards of `luck --dump`).
//!   With G2048_LOADFROM set to the smallest tile sum of the pool, only the tables these games read are loaded.
use g2048::{board::*, gpuleaf::GpuLeaf, net::Net, search::Search, sq::*};
use rayon::prelude::*;
use std::io::Read;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let top: u64 = a[4].parse().unwrap(); let games: u64 = a[5].parse().unwrap(); let seed: u64 = a[6].parse().unwrap(); let ply: u32 = a[7].parse().unwrap();
    let gpu = if a.iter().any(|x| x == "--gpu") { Some(GpuLeaf::start(&net, &a[2]).expect("gpu")) } else { None };
    let arms: Vec<usize> = a.get(8).filter(|s| !s.starts_with("--")).map_or("abc", |s| s.as_str()).bytes().map(|c| (c - b'a') as usize).collect();
    let pool: Option<Vec<u64>> = a.iter().position(|x| x == "--pool").map(|i| std::fs::read(&a[i + 1]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect());
    let games = match &pool { Some(p) => games.min(p.len() as u64), None => games };
    if let (Some(p), Ok(ms)) = (&pool, std::env::var("G2048_LOADFROM")) {
        let ms: u64 = ms.parse().unwrap(); let ts = |b: u64| (0..16).map(|i| (b >> (4 * i)) & 0xF).filter(|&k| k > 0).map(|k| 1u64 << k).sum::<u64>();
        assert!(p[..games as usize].iter().all(|&b| max_exp(b) == 14 && ts(b) >= ms), "a pool board is below G2048_LOADFROM or has no 16384");
    } else { assert!(std::env::var("G2048_LOADFROM").is_err(), "G2048_LOADFROM needs --pool"); }
    let n = ((top - 5) as usize).pow(10);
    let mut store = vec![0.0f32; n];
    { let bytes = unsafe { std::slice::from_raw_parts_mut(store.as_mut_ptr() as *mut u8, n * 4) }; std::fs::File::open(&a[3]).unwrap().read_exact(bytes).unwrap(); }
    let sq = Sq::new(top, store.as_mut_ptr(), &t, Some(&net));
    let done = std::sync::atomic::AtomicU64::new(0); let t0 = std::time::Instant::now();
    // per game and arm: (won, entered the table region, max exponent at the end)
    let res: Vec<[(bool, bool); 3]> = (0..games).into_par_iter().map(|g| {
        let mut plain = Search::new(&net, &t); let mut hyb = Search::new(&net, &t); hyb.sq = Some(&sq); plain.gpu = gpu.as_ref(); hyb.gpu = gpu.as_ref();
        let mut out = [(false, false); 3];
        for &arm in &arms {
            Search::clear_cache();
            let (mut rng, mut b) = match &pool {
                Some(p) => (Rng(seed ^ ((g + 1) * 0x9E3779B97F4A7C15)), p[g as usize]),
                None => { let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let b = new_game(&mut rng); (rng, b) } };
            let mut won = false; let mut ent = false;
            loop {
                let ins = sq.orient(b);
                if ins.is_some() { ent = true; }
                let x = match (arm, ins) {
                    (1, Some(y)) => { let (_, d, _) = sq.best(y); if d == 4 { None } else { Some(t.mv(y, d).0) } }
                    (2, _) => hyb.choose(b, ply).map(|c| c.0),
                    _ => plain.choose(b, ply).map(|c| c.0),
                };
                let Some(x) = x else { break };
                if max_exp(x) >= 15 { won = true; break; }
                b = spawn(x, &mut rng);
            }
            out[arm] = (won, ent);
        }
        let k = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1; if k % 100 == 0 { eprintln!("{k}/{games} games, {:.0} s", t0.elapsed().as_secs_f64()); }
        out
    }).collect();
    let name = ["network alone", "table decides inside", "search with table leaves"];
    println!("{games} games at {ply}-ply, seed {seed}, weights {}, table {}{}", a[1], a[3], pool.as_ref().map_or(String::new(), |_| format!(", from the pool {}", a[a.iter().position(|x| x == "--pool").unwrap() + 1])));
    for &i in &arms {
        let w = res.iter().filter(|r| r[i].0).count(); let e = res.iter().filter(|r| r[i].1).count(); let we = res.iter().filter(|r| r[i].0 && r[i].1).count();
        println!("  {}: 32768 in {:.2}% | enters the table region {:.1}% | from there {:.1}%", name[i], w as f64 / games as f64 * 100.0, e as f64 / games as f64 * 100.0, we as f64 / e.max(1) as f64 * 100.0);
    }
    for (xi, &i) in arms.iter().enumerate() { for &j in &arms[xi + 1..] {
        let lost = res.iter().filter(|r| r[i].0 && !r[j].0).count(); let gained = res.iter().filter(|r| !r[i].0 && r[j].0).count();
        let (k, m) = (lost.min(gained) as u64, (lost + gained) as u64);
        let mut p = 0.0f64; let mut c = 1.0f64; for q in 0..=k { p += c; c = c * (m - q) as f64 / (q + 1) as f64; } let p = (2.0 * p / 2f64.powi(m as i32)).min(1.0);
        println!("  {} -> {}: lost {lost}, gained {gained}, sign test p = {p:.4}", name[i], name[j]);
    } }
}
