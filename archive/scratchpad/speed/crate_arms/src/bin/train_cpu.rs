//! Same TD(0) n-tuple learner on the CPU, Hogwild across threads. Usage: train_cpu SECONDS [threads] [alpha]
use g2048::board::*;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;
const T6: usize = 1 << 24;

#[inline(always)] fn flip_h(b: u64) -> u64 {
    ((b & 0x000F000F000F000F) << 12) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0xF000F000F000F000) >> 12)
}
#[inline(always)] fn flip_v(b: u64) -> u64 {
    (b << 48) | ((b << 16) & 0x0000FFFF00000000) | ((b >> 16) & 0x00000000FFFF0000) | (b >> 48)
}
#[inline(always)] fn feats(b: u64, out: &mut [usize; 32]) {
    let t = transpose(b);
    let s = [b, flip_h(b), flip_v(b), flip_h(flip_v(b)), t, flip_h(t), flip_v(t), flip_h(flip_v(t))];
    for (k, x) in s.iter().enumerate() {
        out[4 * k] = (x & 0xFFFFFF) as usize;
        out[4 * k + 1] = T6 + ((x >> 16) & 0xFFFFFF) as usize;
        out[4 * k + 2] = 2 * T6 + ((x & 0xFFF) | ((x >> 4) & 0xFFF000)) as usize;
        out[4 * k + 3] = 3 * T6 + (((x >> 16) & 0xFFF) | ((x >> 20) & 0xFFF000)) as usize;
    }
}
struct W(*mut f32);
unsafe impl Sync for W {}
impl W {
    #[inline(always)] fn v(&self, b: u64) -> f32 { let mut f = [0; 32]; feats(b, &mut f); f.iter().map(|&i| unsafe { *self.0.add(i) }).sum() }
    #[inline(always)] fn up(&self, b: u64, d: f32) { let mut f = [0; 32]; feats(b, &mut f); for &i in &f { unsafe { *self.0.add(i) += d; } } }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let secs: f64 = a[1].parse().unwrap();
    let threads: usize = a.get(2).map(|s| s.parse().unwrap()).unwrap_or(16);
    let alpha: f32 = a.get(3).map(|s| s.parse().unwrap()).unwrap_or(0.0025);
    let mut wv = vec![0f32; 4 * T6];
    let w = W(wv.as_mut_ptr());
    let t = Tables::new();
    let (moves, games, score, p2048, p8192) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
    let t0 = Instant::now();
    std::thread::scope(|sc| {
        for th in 0..threads {
            let (w, t, moves, games, score, p2048, p8192) = (&w, &t, &moves, &games, &score, &p2048, &p8192);
            sc.spawn(move || {
                let mut rng = Rng(th as u64 * 7919 + 3);
                let mut b = new_game(&mut rng); let mut prev = 0u64; let mut sc_ = 0u64; let mut m = 0u64;
                while t0.elapsed().as_secs_f64() < secs {
                    for _ in 0..1000 {
                        let (mut best, mut ba, mut br) = (f32::MIN, 0u64, 0u32);
                        for d in 0..4 { let (x, r) = t.mv(b, d); if x != b { let v = r as f32 + w.v(x); if v > best { best = v; ba = x; br = r; } } }
                        if ba == 0 {
                            if prev != 0 { w.up(prev, alpha * -w.v(prev)); }
                            games.fetch_add(1, Ordering::Relaxed); score.fetch_add(sc_, Ordering::Relaxed);
                            let mx = max_exp(b); if mx >= 11 { p2048.fetch_add(1, Ordering::Relaxed); } if mx >= 13 { p8192.fetch_add(1, Ordering::Relaxed); }
                            b = new_game(&mut rng); prev = 0; sc_ = 0; continue;
                        }
                        if prev != 0 { w.up(prev, alpha * (best - w.v(prev))); }
                        prev = ba; sc_ += br as u64; b = spawn(ba, &mut rng); m += 1;
                    }
                }
                moves.fetch_add(m, Ordering::Relaxed);
            });
        }
    });
    let dt = t0.elapsed().as_secs_f64();
    let g = games.load(Ordering::Relaxed).max(1) as f64;
    println!("{threads} threads: {:.2} M moves/s, {} games, avg score {:.0} (all games), 2048 {:.1}%, 8192 {:.1}%",
             moves.load(Ordering::Relaxed) as f64 / dt / 1e6, g, score.load(Ordering::Relaxed) as f64 / g,
             p2048.load(Ordering::Relaxed) as f64 / g * 100.0, p8192.load(Ordering::Relaxed) as f64 / g * 100.0);
}
