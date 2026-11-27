//! sqmono G: exact probability table of the squeeze game (src/sq.rs), then tests of monotonicity on every state.
//! a) a 4 spawn against a 2 spawn in the same empty cell  b) one more tile (a 2) against the empty cell
//! c) a tile one step bigger against the tile itself. Prints how often each comparison goes each way.
use g2048::{board::*, sq::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g: u64 = a[1].parse().unwrap(); let t = Tables::new();
    let n = (g as usize).pow(10); let mut store = vec![0.0f32; n];
    let sq = Sq::new(g + 5, store.as_mut_ptr(), &t, None); sq.solve();
    let gs = g as usize; let eps = 1e-6f32;
    // counts: [4>2, 4<2, 4=2, add>, add<, add=, up>, up<, up=], and the largest gaps
    let r = (0..n).into_par_iter().fold(|| ([0u64; 9], [0f32; 6], [0usize; 6]), |mut acc, i| {
        let v = sq.tab.get(i); let mut x = i;
        for k in 0..10 { let e = x % gs; x /= gs;
            if e == 0 {
                let v2 = sq.tab.get(i + sq.pw[k]);
                if gs > 2 { let v4 = sq.tab.get(i + 2 * sq.pw[k]); let d = v4 - v2;
                    if d > eps { acc.0[0] += 1; if d > acc.1[0] { acc.1[0] = d; acc.2[0] = i + sq.pw[k]; } } else if d < -eps { acc.0[1] += 1; if -d > acc.1[1] { acc.1[1] = -d; acc.2[1] = i + sq.pw[k]; } } else { acc.0[2] += 1; } }
                let d = v2 - v;
                if d > eps { acc.0[3] += 1; if d > acc.1[2] { acc.1[2] = d; acc.2[2] = i; } } else if d < -eps { acc.0[4] += 1; if -d > acc.1[3] { acc.1[3] = -d; acc.2[3] = i; } } else { acc.0[5] += 1; }
            } else if e + 1 < gs {
                let d = sq.tab.get(i + sq.pw[k]) - v;
                if d > eps { acc.0[6] += 1; if d > acc.1[4] { acc.1[4] = d; acc.2[4] = i; } } else if d < -eps { acc.0[7] += 1; if -d > acc.1[5] { acc.1[5] = -d; acc.2[5] = i; } } else { acc.0[8] += 1; }
            }
        }
        acc }).reduce(|| ([0u64; 9], [0f32; 6], [0usize; 6]), |mut p, q| { for j in 0..9 { p.0[j] += q.0[j]; } for j in 0..6 { if q.1[j] > p.1[j] { p.1[j] = q.1[j]; p.2[j] = q.2[j]; } } p });
    let show = |i: usize| { let mut x = i; let mut s = String::new(); for _ in 0..10 { s += &format!("{} ", x % gs); x /= gs; } s };
    let pct = |a: u64, b: u64, c: u64| { let s = (a + b + c) as f64; format!("{:.2}% / {:.2}% / {:.2}%", 100.0 * a as f64 / s, 100.0 * b as f64 / s, 100.0 * c as f64 / s) };
    println!("G = {g}, {n} states (value of the state with the player to move; better / worse / equal)");
    println!("4 spawn against 2 spawn in the same cell: {}   largest gaps +{:.4} at [{}], -{:.4} at [{}]", pct(r.0[0], r.0[1], r.0[2]), r.1[0], show(r.2[0]), r.1[1], show(r.2[1]));
    println!("one more 2 against the empty cell:        {}   largest gaps +{:.4} at [{}], -{:.4} at [{}]", pct(r.0[3], r.0[4], r.0[5]), r.1[2], show(r.2[2]), r.1[3], show(r.2[3]));
    println!("a tile one step bigger against the tile:  {}   largest gaps +{:.4} at [{}], -{:.4} at [{}]", pct(r.0[6], r.0[7], r.0[8]), r.1[4], show(r.2[4]), r.1[5], show(r.2[5]));
}
