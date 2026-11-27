//! CPU TD(0) learner for the 8x6 network, same update rule and weight layout as the GPU learner.
//! threads=1 is plain sequential TD (TDL2048 style); more threads share the weights (Hogwild).
//! Usage: train_seq NAME SECONDS THREADS ALPHA [init_weights]   writes runs/NAME.csv and weights/NAME.bin
use g2048::board::*;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;
const PATS: [[u32; 6]; 8] = [[0,1,2,4,5,6],[4,5,6,7,8,9],[0,1,2,3,4,5],[2,3,4,5,6,9],[0,1,2,5,9,10],[3,4,5,6,7,8],[1,3,4,5,6,7],[0,1,4,8,9,10]];
#[inline(always)] fn flip_h(b: u64) -> u64 {
    ((b & 0x000F000F000F000F) << 12) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0xF000F000F000F000) >> 12)
}
#[inline(always)] fn flip_v(b: u64) -> u64 {
    (b << 48) | ((b << 16) & 0x0000FFFF00000000) | ((b >> 16) & 0x00000000FFFF0000) | (b >> 48)
}
#[inline(always)] fn feats(b: u64, out: &mut [usize; 64]) {
    let t = transpose(b);
    let s = [b, flip_h(b), flip_v(b), flip_h(flip_v(b)), t, flip_h(t), flip_v(t), flip_h(flip_v(t))];
    for (k, x) in s.iter().enumerate() {
        for (p, cells) in PATS.iter().enumerate() {
            let mut i = 0usize;
            for (j, &c) in cells.iter().enumerate() { i |= (((x >> (4 * c)) & 0xF) as usize) << (4 * j); }
            out[8 * k + p] = (p << 24) | i;
        }
    }
}
struct W(*mut f32);
unsafe impl Sync for W {}
impl W {
    #[inline(always)] fn v(&self, b: u64) -> f32 { let mut f = [0; 64]; feats(b, &mut f); f.iter().map(|&i| unsafe { *self.0.add(i) }).sum() }
    #[inline(always)] fn up(&self, b: u64, d: f32) { let mut f = [0; 64]; feats(b, &mut f); for &i in &f { unsafe { *self.0.add(i) += d; } } }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let name = a[1].clone();
    let secs: f64 = a[2].parse().unwrap();
    let threads: usize = a[3].parse().unwrap();
    let alpha: f32 = a[4].parse().unwrap();
    let mut wv = match a.get(5) {
        Some(p) => std::fs::read(p).unwrap().chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect(),
        None => vec![0f32; 8 << 24],
    };
    let w = W(wv.as_mut_ptr());
    let t = Tables::new();
    // window stats: [moves, games, score, hist 0..16]
    let st: Vec<AtomicU64> = (0..19).map(|_| AtomicU64::new(0)).collect();
    let t0 = Instant::now();
    let mut csv = std::fs::File::create(format!("runs/{name}.csv")).unwrap();
    writeln!(csv, "secs,moves,games,avg_score,p2048,p4096,p8192,p16384,p32768,mmoves_s").unwrap();
    let total = AtomicU64::new(0);
    std::thread::scope(|sc| {
        for th in 0..threads {
            let (w, t, st) = (&w, &t, &st);
            sc.spawn(move || {
                let mut rng = Rng(th as u64 * 7919 + 3);
                let mut b = new_game(&mut rng); let mut prev = 0u64; let mut sc_ = 0u64;
                while t0.elapsed().as_secs_f64() < secs {
                    let mut m = 0u64;
                    for _ in 0..4096 {
                        let (mut best, mut ba, mut br) = (f32::MIN, 0u64, 0u32);
                        for d in 0..4 { let (x, r) = t.mv(b, d); if x != b { let v = r as f32 + w.v(x); if v > best { best = v; ba = x; br = r; } } }
                        if ba == 0 {
                            if prev != 0 { w.up(prev, alpha * -w.v(prev)); }
                            st[1].fetch_add(1, Ordering::Relaxed); st[2].fetch_add(sc_, Ordering::Relaxed);
                            st[3 + max_exp(b) as usize].fetch_add(1, Ordering::Relaxed);
                            b = new_game(&mut rng); prev = 0; sc_ = 0; continue;
                        }
                        if prev != 0 { w.up(prev, alpha * (best - w.v(prev))); }
                        prev = ba; sc_ += br as u64; b = spawn(ba, &mut rng); m += 1;
                    }
                    st[0].fetch_add(m, Ordering::Relaxed);
                }
            });
        }
        // reporter
        let mut last = 0.0f64; let mut next = 30.0f64;
        while t0.elapsed().as_secs_f64() < secs {
            std::thread::sleep(std::time::Duration::from_millis(200));
            let el = t0.elapsed().as_secs_f64();
            if el < next { continue; }
            let v: Vec<u64> = st.iter().map(|x| x.swap(0, Ordering::Relaxed)).collect();
            let g = v[1].max(1) as f64;
            let ge = |e: usize| -> f64 { v[3 + e..].iter().sum::<u64>() as f64 / g * 100.0 };
            let tot = total.fetch_add(v[0], Ordering::Relaxed) + v[0];
            let line = format!("{:.0},{},{},{:.0},{:.2},{:.2},{:.2},{:.3},{:.4},{:.2}", el, tot, v[1], v[2] as f64 / g,
                               ge(11), ge(12), ge(13), ge(14), ge(15), v[0] as f64 / (el - last) / 1e6);
            writeln!(csv, "{line}").unwrap(); csv.flush().unwrap(); println!("{line}");
            last = el; next += 30.0;
        }
    });
    let bytes: Vec<u8> = wv.iter().flat_map(|f| f.to_le_bytes()).collect();
    std::fs::write(format!("weights/{name}.bin"), bytes).unwrap();
}
