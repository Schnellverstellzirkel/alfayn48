//! How much of a TD update survives float32 rounding? Greedy games with frozen weights; for each transition the TD
//! error delta = r + V(s'') - V(s') (death: -V(s')) is applied to the 64 touched weights in f32 arithmetic, at several
//! per-weight rates, without changing the weights. Reports intended vs actual total change (signed) and the lost share.
//! fp32check WEIGHTS NET GAMES
use g2048::{board::*, net::{Net, syms}, search::Search};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new(); let games: u64 = a[3].parse().unwrap();
    let rates = [1.5625e-3f64, 1.5625e-4, 1.5625e-5];
    // per rate: intended sum, actual sum, sum |intended|, sum |actual - intended|, positives lost, negatives lost
    let mut acc = vec![[0f64; 6]; rates.len()];
    let (mut npos, mut nneg, mut spos, mut sneg) = (0u64, 0u64, 0f64, 0f64);
    let s = Search::new(&net, &t);
    for g in 0..games {
        let mut rng = Rng(g * 2654435761 + 7); let mut b = new_game(&mut rng);
        let mut prev: Option<u64> = None;
        loop {
            let ch = s.choose(b, 1);
            let (delta, done) = match (prev, ch) {
                (Some(p), Some((x, r, _))) => (r as f64 + net.v(x) as f64 - net.v(p) as f64, false),
                (Some(p), None) => (-(net.v(p) as f64), true),
                (None, _) => (0.0, ch.is_none()),
            };
            if let Some(p) = prev {
                if delta > 0.0 { npos += 1; spos += delta } else { nneg += 1; sneg += delta }
                let base = net.stage_base(p);
                for x in syms(p) { for pi in 0..net.pats.len() {
                    let w = net.w[base + ((pi << net.sh) | net.index(x, pi))];
                    for (k, &al) in rates.iter().enumerate() {
                        let d = al * delta; let nw = w + d as f32; let act = (nw - w) as f64;
                        let e = &mut acc[k]; e[0] += d; e[1] += act; e[2] += d.abs(); e[3] += (act - d).abs();
                        if act == 0.0 && d != 0.0 { if d > 0.0 { e[4] += d } else { e[5] += d } }
                    }
                }}
            }
            if done { break; }
            let (x, _, _) = ch.unwrap(); prev = Some(x); b = spawn(x, &mut rng);
        }
    }
    println!("transitions: {npos} positive (mean {:.1}), {nneg} non-positive (mean {:.1})", spos / npos as f64, sneg / nneg as f64);
    for (k, &al) in rates.iter().enumerate() { let e = acc[k];
        println!("rate {al:.4e}: intended net {:+.4e}, actual net {:+.4e}, error share {:.1}%, dropped positive {:.4e}, dropped negative {:.4e}",
                 e[0], e[1], 100.0 * e[3] / e[2], e[4], e[5]); }
}
