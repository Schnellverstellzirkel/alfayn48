//! distill NET ARCH LABELS OUT [--eta E] [--epochs K] [--hold H] [--seed S]: fit a network toward labelled afterstate
//! values (networks agent, 2026-11-20). LABELS is a file of `luck --label` records of 16 bytes: the afterstate (u64), its
//! value with the labeller's search (f32: the points still to come), and the reward of the move (u32, bit 31 on the first
//! record of a board). The fit is plain stochastic gradient on the squared error of v(afterstate): the 64 weights that
//! the board reads (8 symmetries x 8 patterns, the table of its stage) each move by eta x error / 64. Records are visited
//! in a shuffled order, on all cores at once without locks (an update can be lost when two boards share a weight; at
//! these sizes that is rare and harmless for a fit). Every H-th record (default 20) is held out: the mean squared error
//! and the mean error on the held-out records are printed before the fit and after each epoch. OUT.eK is written after
//! epoch K, OUT after the last epoch (raw f32, the format of NET). The table rule of the stages comes from the
//! environment (G2048_SUMSPLIT, G2048_TIGHT, G2048_TMAP), as for every reader of the network.
use g2048::{board::*, net::{load_f32, syms, Net}};
use rayon::prelude::*;

fn opt(a: &[String], k: &str) -> Option<String> { a.iter().position(|x| x == k).map(|i| a[i + 1].clone()) }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (path, arch, labels, out) = (&a[1], &a[2], &a[3], &a[4]);
    let eta: f32 = opt(&a, "--eta").map_or(0.1, |x| x.parse().unwrap());
    let epochs: usize = opt(&a, "--epochs").map_or(2, |x| x.parse().unwrap());
    let hold: usize = opt(&a, "--hold").map_or(20, |x| x.parse().unwrap());
    let seed: u64 = opt(&a, "--seed").map_or(1, |x| x.parse().unwrap());
    let t0 = std::time::Instant::now();
    let mut net = Net::from_weights(load_f32(path), arch);
    let raw = std::fs::read(labels).expect("labels");
    let recs: Vec<(u64, f32)> = raw.chunks_exact(16).map(|c| (u64::from_le_bytes(c[0..8].try_into().unwrap()), f32::from_le_bytes(c[8..12].try_into().unwrap()))).collect();
    let (held, train): (Vec<usize>, Vec<usize>) = (0..recs.len()).partition(|i| i % hold == 0);
    println!("distill | {} records ({} held out) from {} | eta {} | {} epochs | loaded in {:.0} s", recs.len(), held.len(), labels, eta, epochs, t0.elapsed().as_secs_f64());
    let report = |net: &Net, tag: &str| {
        let (se, e): (f64, f64) = held.par_iter().map(|&i| { let (x, y) = recs[i]; let d = (y - net.v(x)) as f64; (d * d, d) }).reduce(|| (0.0, 0.0), |p, q| (p.0 + q.0, p.1 + q.1));
        let n = held.len().max(1) as f64;
        println!("distill | {tag}: held-out rms error {:.1}, mean error {:+.1} (label minus network) | {:.0} s", (se / n).sqrt(), e / n, t0.elapsed().as_secs_f64());
    };
    report(&net, "before");
    let np = net.pats.len(); let sh = net.sh;
    let wp = net.w.as_mut_ptr() as usize;
    let mut order = train.clone();
    let mut rng = seed ^ 0x9E3779B97F4A7C15;
    for ep in 1..=epochs {
        for i in (1..order.len()).rev() { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; let j = (rng % (i as u64 + 1)) as usize; order.swap(i, j); }
        let nr = &net;
        order.par_chunks(4096).for_each(|ch| {
            let w = wp as *mut f32;
            for &i in ch {
                let (x, y) = recs[i];
                let base = nr.stage_base(x);
                let step = eta * (y - nr.v(x)) / (8 * np) as f32;
                for s in syms(x) { for p in 0..np { unsafe { *w.add(base + ((p << sh) | nr.index(s, p))) += step; } } }
            }
        });
        report(&net, &format!("epoch {ep}"));
        let bytes: &[u8] = unsafe { std::slice::from_raw_parts(net.w.as_ptr() as *const u8, 4 * net.w.len()) };
        let f = if ep == epochs { out.clone() } else { format!("{out}.e{ep}") };
        std::fs::write(&f, bytes).expect("write");
        println!("distill | wrote {f}");
    }
}
