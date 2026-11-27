//! tdalt NET ARCH TRACE... (networks agent 2026-11-23, coordinator 08:00): the played afterstate against the unplayed ones.
//! TRACE files are `luck --trace F --tracex` output (b0 x0 b1 x1 ... bT, then a zero word). For every board b_k with two or
//! more legal moves, each move d gives q_d = r_d + v(afterstate_d) under NET. The played move is the one whose afterstate is
//! x_k. Per table of the played afterstate it prints: boards, the share where the played move is the 1-ply argmax of q, the
//! mean of q_played - max q_unplayed, and the mean v of the played and of the unplayed afterstates. A fit that lowers only
//! the played afterstates shows as a falling argmax share and a falling gap. The table rule comes from the environment.
use g2048::{board::*, net::{Net, W}};
use rayon::prelude::*;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (path, arch) = (&a[1], &a[2]);
    let net = Net::from_weights(W::load(path), arch);
    let t = Tables::new();
    // per table: boards, played is argmax, sum of gap, sum v played, sum v unplayed, count unplayed
    let mut acc = vec![[0f64; 6]; 16];
    for f in &a[3..] {
        let w: Vec<u64> = g2048::repr_trace::read_any(f);
        let mut games: Vec<&[u64]> = Vec::new(); let mut s = 0usize;
        while s < w.len() { let mut e = s; while e < w.len() && w[e] != 0 { e += 1; } if e == w.len() { break; } if e > s { games.push(&w[s..e]); } s = e + 1; }
        let part = games.par_iter().fold(|| vec![[0f64; 6]; 16], |mut acc, g| {
            let mut k = 0usize;
            while k + 1 < g.len() {
                let (b, x) = (g[k], g[k + 1]);
                let mut q = Vec::with_capacity(4); let mut pi = None;
                for d in 0..4 { let (m, r) = t.mv(b, d); if m == b { continue; } if m == x && pi.is_none() { pi = Some(q.len()); } q.push((r as f64 + net.v(m) as f64, net.v(m) as f64)); }
                k += 2;
                let Some(p) = pi else { continue };
                if q.len() < 2 { continue; }
                let tb = net.table_of(x).min(15);
                let best_un = q.iter().enumerate().filter(|&(i, _)| i != p).map(|(_, v)| v.0).fold(f64::MIN, f64::max);
                let e = &mut acc[tb];
                e[0] += 1.0; if q[p].0 >= best_un { e[1] += 1.0; } e[2] += q[p].0 - best_un; e[3] += q[p].1;
                for (i, v) in q.iter().enumerate() { if i != p { e[4] += v.1; e[5] += 1.0; } }
            }
            acc
        }).reduce(|| vec![[0f64; 6]; 16], |mut x, y| { for i in 0..16 { for j in 0..6 { x[i][j] += y[i][j]; } } x });
        for i in 0..16 { for j in 0..6 { acc[i][j] += part[i][j]; } }
    }
    let tot = acc.iter().fold([0f64; 6], |mut s, e| { for j in 0..6 { s[j] += e[j]; } s });
    let line = |name: String, e: &[f64; 6]| println!("tdalt | {name}: {:9} boards | played is the 1-ply argmax {:6.2}% | played - best unplayed {:+9.0} | v played {:9.0} | v unplayed {:9.0}",
        e[0] as u64, 100.0 * e[1] / e[0].max(1.0), e[2] / e[0].max(1.0), e[3] / e[0].max(1.0), e[4] / e[5].max(1.0));
    println!("tdalt | {path}");
    line("all     ".into(), &tot);
    for i in 0..16 { if acc[i][0] > 0.0 { line(format!("table {i:2}"), &acc[i]); } }
}
