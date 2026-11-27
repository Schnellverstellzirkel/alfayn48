//! Where does the table player still lose? Same games as sqplay, with a record of how each game leaves the table.
//! A table move leaves the table in two ways: it makes the 2^G tile with the lock in place (goal exit),
//! or it moves a locked tile (break exit). After an exit the network plays at PLY until the board is in the table again.
//! sqdiag WEIGHTS NET TABLE TOP GAMES SEED PLY
use g2048::{board::*, net::Net, search::Search, sq::*};
use rayon::prelude::*;
use std::io::Read;
#[derive(Default, Clone)]
struct G { p_ent: bool, p_won: bool, ent: bool, won: bool, goal: u32, brk: u32, last: u8, since: u32, dead_in: bool, tmoves: u32, forced: u32, brk_first_free: i64 }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new();
    let top: u64 = a[4].parse().unwrap(); let games: u64 = a[5].parse().unwrap(); let seed: u64 = a[6].parse().unwrap(); let ply: u32 = a[7].parse().unwrap();
    let n = ((top - 5) as usize).pow(10);
    let mut store = vec![0.0f32; n];
    { let bytes = unsafe { std::slice::from_raw_parts_mut(store.as_mut_ptr() as *mut u8, n * 4) }; std::fs::File::open(&a[3]).unwrap().read_exact(bytes).unwrap(); }
    let sq = Sq::new(top, store.as_mut_ptr(), &t, Some(&net));
    let free_sum = |b: u64| -> i64 { FREE.iter().map(|&c| { let e = (b >> (4 * c)) & 0xF; if e == 0 { 0 } else { 1i64 << e } }).sum() };
    let res: Vec<G> = (0..games).into_par_iter().map(|g| {
        let s = Search::new(&net, &t); let mut o = G::default(); o.brk_first_free = -1;
        for arm in 0..2 {
            Search::clear_cache();
            let mut rng = Rng(seed ^ (g * 0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng); let mut won = false;
            loop {
                let mut x = None;
                if let Some(y) = sq.orient(b) {
                    if arm == 0 { o.p_ent = true; } else {
                        o.ent = true;
                        let (_, d, ins) = sq.best(y);
                        if d == 4 { o.dead_in = true; break; }
                        let z = t.mv(y, d).0; o.tmoves += 1;
                        if !ins {
                            // could the table have stayed inside?
                            let stay = (0..4).any(|d| { let q = t.mv(y, d).0; q != y && sq.inside(q) });
                            if (z & BMASK) == sq.block { o.goal += 1; o.last = 1; } else { o.brk += 1; o.last = 2; if !stay { o.forced += 1; } if o.brk_first_free < 0 { o.brk_first_free = free_sum(y); } }
                            if std::env::var("SQSHOW").is_ok() { let ex: Vec<String> = (0..4).map(|d| { let (q, r) = t.mv(y, d); if q == y { "-".into() } else { format!("{}{:.0}", if sq.inside(q) { "in " } else if (q & BMASK) == sq.block { "goal " } else { "brk " }, r as f32 + if sq.inside(q) { sq.after(q) } else { net.v(q) }) } }).collect(); eprintln!("game {g} exit by move {d}: values by move {:?}\n{}after:\n{}", ex, show(y), show(z)); }
                            o.since = 0;
                        }
                        x = Some(z);
                    }
                }
                if x.is_none() { x = s.choose(b, ply).map(|c| c.0); if arm == 1 { o.since += 1; } }
                let Some(x) = x else { break };
                if max_exp(x) >= 15 { won = true; break; }
                b = spawn(x, &mut rng);
            }
            if arm == 0 { o.p_won = won; } else { o.won = won; }
        }
        o
    }).collect();
    let pct = |k: usize, m: usize| format!("{:.1}% ({k} of {m})", k as f64 / m.max(1) as f64 * 100.0);
    let pe: Vec<&G> = res.iter().filter(|r| r.p_ent).collect(); let te: Vec<&G> = res.iter().filter(|r| r.ent).collect();
    println!("{games} games at {ply}-ply");
    println!("network alone: enters the table region {}, reaches 32768 from there {}", pct(pe.len(), res.len()), pct(pe.iter().filter(|r| r.p_won).count(), pe.len()));
    println!("with the table: enters {}, reaches 32768 from there {}", pct(te.len(), res.len()), pct(te.iter().filter(|r| r.won).count(), te.len()));
    let w = |f: &dyn Fn(&G) -> bool| { let v: Vec<&&G> = te.iter().filter(|r| f(r)).collect(); format!("{} of entering games, win rate {}", pct(v.len(), te.len()), pct(v.iter().filter(|r| r.won).count(), v.len())) };
    println!("games with a goal exit (512 made, lock in place): {}", w(&|r| r.goal > 0));
    println!("games with no break exit: {}", w(&|r| r.brk == 0));
    println!("games with 1 or 2 break exits: {}", w(&|r| r.brk >= 1 && r.brk <= 2));
    println!("games with 3 or more break exits: {}", w(&|r| r.brk >= 3));
    let tb: u64 = te.iter().map(|r| r.brk as u64).sum(); let tf: u64 = te.iter().map(|r| r.forced as u64).sum(); let tm: u64 = te.iter().map(|r| r.tmoves as u64).sum();
    println!("break exits per entering game: {:.2}; forced (no move stays inside): {:.1}% of them; table moves per entering game: {:.0}", tb as f64 / te.len().max(1) as f64, tf as f64 / tb.max(1) as f64 * 100.0, tm as f64 / te.len().max(1) as f64);
    let lost: Vec<&&G> = te.iter().filter(|r| !r.won).collect();
    println!("lost entering games: {}", lost.len());
    println!("   died on a board inside the table: {}", pct(lost.iter().filter(|r| r.dead_in).count(), lost.len()));
    for (k, name) in [(1u8, "goal exit"), (2, "break exit")] {
        let mut v: Vec<u32> = lost.iter().filter(|r| !r.dead_in && r.last == k).map(|r| r.since).collect(); v.sort();
        println!("   died outside, last exit was a {name}: {}; moves from that exit to the death: median {}, 10th to 90th percentile {} to {}", pct(v.len(), lost.len()),
            v.get(v.len() / 2).copied().unwrap_or(0), v.get(v.len() / 10).copied().unwrap_or(0), v.get(v.len() * 9 / 10).copied().unwrap_or(0));
    }
    let mut fs: Vec<i64> = te.iter().filter(|r| r.brk_first_free >= 0).map(|r| r.brk_first_free).collect(); fs.sort();
    if !fs.is_empty() { println!("sum of the free tiles at the first break exit: median {}, 10th to 90th percentile {} to {}", fs[fs.len() / 2], fs[fs.len() / 10], fs[fs.len() * 9 / 10]); }
}
