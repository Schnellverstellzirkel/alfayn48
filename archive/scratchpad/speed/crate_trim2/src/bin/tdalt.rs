//! tdalt NET ARCH TRACE... (networks agent 2026-11-23, coordinator 08:00): the played afterstate against the unplayed ones.
//! TRACE files are `luck --trace F --tracex` output (b0 x0 b1 x1 ... bT, then a zero word). For every board b_k with two or
//! more legal moves, each move d gives q_d = r_d + v(afterstate_d) under NET. The played move is the one whose afterstate is
//! x_k. Per table of the played afterstate it prints: boards, the share where the played move is the 1-ply argmax of q, the
//! mean of q_played - max q_unplayed, and the mean v of the played and of the unplayed afterstates. A fit that lowers only
//! the played afterstates shows as a falling argmax share and a falling gap. The table rule comes from the environment.
//! 2026-11-23 14:55 (round 2 ideas 2 and 9): it also prints, per table, the mean spread (standard deviation) of the 64
//! lookups of the played and of the unplayed afterstates (a confidence signal: untrained weights give inconsistent parts),
//! and with G2048_ALTREF=REFNET a leaf-level check: from each unplayed afterstate, one random spawn, then the share of
//! those off-path boards where NET's 1-ply move equals REFNET's (the search lands there; the root check does not see it).
use g2048::{board::*, net::{Net, W}};
use rayon::prelude::*;

thread_local! { static MIS: std::cell::RefCell<Vec<[f64; 2]>> = std::cell::RefCell::new(vec![[0f64; 2]; 16]); }
static MISALL: std::sync::Mutex<Vec<[f64; 2]>> = std::sync::Mutex::new(Vec::new());
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (path, arch) = (&a[1], &a[2]);
    let net = Net::from_weights(W::load(path), arch);
    let rnet = std::env::var("G2048_ALTREF").ok().map(|r| Net::from_weights(W::load(&r), arch));
    let t = Tables::new();
    let np = net.pats.len(); let sh = net.sh; let wp = net.w.as_ptr() as usize;
    let spread = |x: u64| -> f64 { let w = wp as *const f32; let base = net.stage_base(x); let (mut s1, mut s2, mut n) = (0f64, 0f64, 0f64);
        for sy in g2048::net::syms(x) { for p in 0..np { let v = unsafe { *w.add(base + ((p << sh) | net.index(sy, p))) } as f64; s1 += v; s2 += v * v; n += 1.0; } }
        let sd = (s2 / n - (s1 / n).powi(2)).max(0.0).sqrt(); if std::env::var("G2048_ALTCV").map_or(false, |v| v == "1") { sd / (s1 / n).abs().max(1.0) } else { sd } };
    let best1 = |nt: &Net, b: u64| -> Option<usize> { let mut bd = None; let mut bv = f32::MIN; for d in 0..4 { let (m, r) = t.mv(b, d); if m == b { continue; } let q = r as f32 + nt.v(m); if q > bv { bv = q; bd = Some(d); } } bd };
    // per table: spread played sum, n played, spread unplayed sum, n unplayed, leaf boards, leaf agreements
    let mut ex = vec![[0f64; 6]; 16];
    // per table: boards, played is argmax, sum of gap, sum v played, sum v unplayed, count unplayed
    let mut acc = vec![[0f64; 6]; 16];
    for f in &a[3..] {
        let w: Vec<u64> = g2048::repr_trace::read_any(f);
        let mut games: Vec<&[u64]> = Vec::new(); let mut s = 0usize;
        while s < w.len() { let mut e = s; while e < w.len() && w[e] != 0 { e += 1; } if e == w.len() { break; } if e > s { games.push(&w[s..e]); } s = e + 1; }
        let part = games.par_iter().enumerate().fold(|| (vec![[0f64; 6]; 16], vec![[0f64; 6]; 16]), |(mut acc, mut ea), (gi, g)| {
            let mut k = 0usize; let mut rng = Rng(0x9E3779B97F4A7C15 ^ (gi as u64 + 1));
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
                let f = &mut ea[tb]; f[0] += spread(x); f[1] += 1.0;
                if q[p].0 < best_un { let mut bm = 0u64; let mut bq = f64::MIN; for d in 0..4 { let (m, r) = t.mv(b, d); if m == b || m == x { continue; } let qq = r as f64 + net.v(m) as f64; if qq > bq { bq = qq; bm = m; } }
                    MIS.with(|c| { let mut c = c.borrow_mut(); c[tb][0] += 1.0; if spread(bm) > spread(x) { c[tb][1] += 1.0; } }); }
                for d in 0..4 { let (m, _) = t.mv(b, d); if m == b || m == x { continue; } f[2] += spread(m); f[3] += 1.0;
                    if let Some(rn) = &rnet { let b2 = spawn(m, &mut rng); if let (Some(a1), Some(a2)) = (best1(&net, b2), best1(rn, b2)) { f[4] += 1.0; if a1 == a2 { f[5] += 1.0; } } } }
            }
            (acc, ea)
        }).reduce(|| (vec![[0f64; 6]; 16], vec![[0f64; 6]; 16]), |(mut x, mut xe), (y, ye)| { for i in 0..16 { for j in 0..6 { x[i][j] += y[i][j]; xe[i][j] += ye[i][j]; } } (x, xe) });
        for i in 0..16 { for j in 0..6 { acc[i][j] += part.0[i][j]; ex[i][j] += part.1[i][j]; } }
    }
    let tot = acc.iter().fold([0f64; 6], |mut s, e| { for j in 0..6 { s[j] += e[j]; } s });
    let line = |name: String, e: &[f64; 6]| println!("tdalt | {name}: {:9} boards | played is the 1-ply argmax {:6.2}% | played - best unplayed {:+9.0} | v played {:9.0} | v unplayed {:9.0}",
        e[0] as u64, 100.0 * e[1] / e[0].max(1.0), e[2] / e[0].max(1.0), e[3] / e[0].max(1.0), e[4] / e[5].max(1.0));
    println!("tdalt | {path}");
    line("all     ".into(), &tot);
    for i in 0..16 { if acc[i][0] > 0.0 { line(format!("table {i:2}"), &acc[i]); } }
    rayon::broadcast(|_| MIS.with(|c| { let c = c.borrow(); let mut g = MISALL.lock().unwrap(); if g.is_empty() { g.resize(16, [0.0; 2]); } for i in 0..16 { g[i][0] += c[i][0]; g[i][1] += c[i][1]; } }));
    MIS.with(|c| { let c = c.borrow(); let mut g = MISALL.lock().unwrap(); if g.is_empty() { g.resize(16, [0.0; 2]); } for i in 0..16 { g[i][0] += c[i][0]; g[i][1] += c[i][1]; } });
    let mis = MISALL.lock().unwrap().clone();
    for i in 0..16 { if i < mis.len() && mis[i][0] > 0.0 { println!("tdalt | table {i:2}: 1-ply mistakes {:9} | the wrong argmax has the larger spread on {:6.2}%", mis[i][0] as u64, 100.0 * mis[i][1] / mis[i][0]); } }
    for i in 0..16 { let e = &ex[i]; if e[1] > 0.0 { println!("tdalt | table {i:2}: lookup spread played {:8.1} | unplayed {:8.1}{}", e[0] / e[1], e[2] / e[3].max(1.0),
        if rnet.is_some() { format!(" | leaf boards {:9} | 1-ply move equal to the reference {:6.2}%", e[4] as u64, 100.0 * e[5] / e[4].max(1.0)) } else { String::new() }); } }
}
