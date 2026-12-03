use anyhow::Result;
use rayon::prelude::*;
use std::fs::File;
use std::io::{Read, Write};
use std::time::Instant;

const PATS: [[usize; 6]; 8] = [
    [0, 1, 2, 4, 5, 6], [4, 5, 6, 7, 8, 9], [0, 1, 2, 3, 4, 5], [2, 3, 4, 5, 6, 9],
    [0, 1, 2, 5, 9, 10], [3, 4, 5, 6, 7, 8], [1, 3, 4, 5, 6, 7], [0, 1, 4, 8, 9, 10],
];
const N14: usize = 7_529_536;
const POW14: [usize; 6] = [1, 14, 196, 2744, 38416, 537824];

#[inline(always)] fn transpose(b: u64) -> u64 {
    let a = (b & 0xF0F0_0F0F_F0F0_0F0F) | ((b & 0x0000_F0F0_0000_F0F0) << 12) | ((b & 0x0F0F_0000_0F0F_0000) >> 12);
    (a & 0xFF00_FF00_00FF_00FF) | ((a & 0x00FF_00FF_0000_0000) >> 24) | ((a & 0x0000_0000_FF00_FF00) << 24)
}
#[inline(always)] fn flip_h(b: u64) -> u64 { ((b & 0x000F_000F_000F_000F) << 12) | ((b & 0x00F0_00F0_00F0_00F0) << 4) | ((b & 0x0F00_0F00_0F00_0F00) >> 4) | ((b & 0xF000_F000_F000_F000) >> 12) }
#[inline(always)] fn flip_v(b: u64) -> u64 { (b << 48) | ((b << 16) & 0x0000_FFFF_0000_0000) | ((b >> 16) & 0x0000_0000_FFFF_0000) | (b >> 48) }
#[inline(always)] fn syms(b: u64) -> [u64; 8] { let t = transpose(b); let fv = flip_v(b); let ft = flip_v(t); [b, flip_h(b), fv, flip_h(fv), t, flip_h(t), ft, flip_h(ft)] }
#[inline(always)] fn max_exp_u64(b: u64) -> u32 { let mut mx = 0u32; for i in 0..16 { let e = ((b >> (4 * i)) & 0xF) as u32; if e > mx { mx = e; } } mx }
#[inline(always)] fn wyrand(s: &mut u64) -> u64 { *s = s.wrapping_add(0xa076_1d64_78bd_642f); let t = (*s as u128).wrapping_mul((*s ^ 0xe703_7ed1_a0b4_28db) as u128); (t as u64) ^ ((t >> 64) as u64) }
#[inline(always)] fn spawn_tile(b: u64, rng: &mut u64) -> u64 {
    let mut emp = [0usize; 16]; let mut ne = 0usize;
    for i in 0..16 { if ((b >> (4 * i)) & 0xF) == 0 { emp[ne] = i; ne += 1; } }
    if ne == 0 { return b; }
    let c = emp[(wyrand(rng) as usize) % ne];
    let v = if (wyrand(rng) & 0xFFFF) < 6554 { 2u64 } else { 1u64 };
    b | (v << (4 * c))
}

struct Tables { rl: Vec<u16>, rr: Vec<u16>, rs: Vec<u32> }
impl Tables {
    fn new() -> Self {
        let mut rl = vec![0u16; 65536]; let mut rr = vec![0u16; 65536]; let mut rs = vec![0u32; 65536];
        for r in 0..65536usize {
            let mut a = [(r & 15) as u8, ((r >> 4) & 15) as u8, ((r >> 8) & 15) as u8, ((r >> 12) & 15) as u8];
            let mut sc = 0u32; let mut out = [0u8; 4]; let mut o = 0; let mut i = 0;
            let mut nz = [0u8; 4]; let mut n = 0;
            for &x in &a { if x != 0 { nz[n] = x; n += 1; } }
            while i < n {
                if i + 1 < n && nz[i] == nz[i + 1] && nz[i] < 15 { let m = nz[i] + 1; out[o] = m; o += 1; sc += 1u32 << m; i += 2; }
                else { out[o] = nz[i]; o += 1; i += 1; }
            }
            rl[r] = (out[0] as u16) | ((out[1] as u16) << 4) | ((out[2] as u16) << 8) | ((out[3] as u16) << 12);
            rs[r] = sc;
            a.reverse();
            let mut n2 = 0; for &x in &a { if x != 0 { nz[n2] = x; n2 += 1; } }
            let mut out2 = [0u8; 4]; let mut o2 = 0; let mut j = 0;
            while j < n2 {
                if j + 1 < n2 && nz[j] == nz[j + 1] && nz[j] < 15 { out2[o2] = nz[j] + 1; o2 += 1; j += 2; }
                else { out2[o2] = nz[j]; o2 += 1; j += 1; }
            }
            out2.reverse();
            rr[r] = (out2[0] as u16) | ((out2[1] as u16) << 4) | ((out2[2] as u16) << 8) | ((out2[3] as u16) << 12);
        }
        Self { rl, rr, rs }
    }
    #[inline(always)]
    fn mv(&self, b: u64, d: usize) -> (u64, u32) {
        match d {
            0 => { let mut nb = 0u64; let mut sc = 0u32; for r in 0..4 { let row = ((b >> (16 * r)) & 0xFFFF) as usize; nb |= (self.rl[row] as u64) << (16 * r); sc += self.rs[row]; } (nb, sc) }
            1 => { let mut nb = 0u64; let mut sc = 0u32; for r in 0..4 { let row = ((b >> (16 * r)) & 0xFFFF) as usize; nb |= (self.rr[row] as u64) << (16 * r); sc += self.rs[row]; } (nb, sc) }
            2 => { let t = transpose(b); let mut nb = 0u64; let mut sc = 0u32; for r in 0..4 { let row = ((t >> (16 * r)) & 0xFFFF) as usize; nb |= (self.rl[row] as u64) << (16 * r); sc += self.rs[row]; } (transpose(nb), sc) }
            _ => { let t = transpose(b); let mut nb = 0u64; let mut sc = 0u32; for r in 0..4 { let row = ((t >> (16 * r)) & 0xFFFF) as usize; nb |= (self.rr[row] as u64) << (16 * r); sc += self.rs[row]; } (transpose(nb), sc) }
        }
    }
}

#[inline(always)]
fn eval_s0(s0: &[f32], b: u64) -> f32 {
    let mut phi = 0.0f32;
    for i in 0..16 {
        let e = ((b >> (4 * i)) & 0xF) as u32;
        if e >= 2 { phi += ((e - 1) * (1u32 << e)) as f32; }
    }
    let sb = syms(b);
    let mut acc = phi;
    for pat in 0..8 {
        let pt = &PATS[pat]; let o = pat * N14;
        for s in 0..8 {
            let bs = sb[s];
            let mut k = 0usize;
            for j in 0..6 {
                let mut e = ((bs >> (4 * pt[j])) & 0xF) as usize;
                if e > 13 { e = 13; }
                k += e * POW14[j];
            }
            acc += unsafe { *s0.get_unchecked(o + k) };
        }
    }
    acc
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let out_path = args.get(1).map(|s| s.as_str()).unwrap_or("/mnt/steamlibrary/alfayn_rg/pool_16k.u64");
    let target: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(16384);
    let t0 = Instant::now();
    let mut buf = vec![0u8; 8 * N14 * 4];
    File::open("/mnt/steamlibrary/alfayn_rg/checkpoints/s3_2152_ga.f32")?.read_exact(&mut buf)?;
    let s0: Vec<f32> = buf.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
    let tbl = Tables::new();

    let n_try = (target * 13) / 10;
    let boards: Vec<u64> = (0..n_try as u64).into_par_iter().filter_map(|gi| {
        let mut rng = (gi.wrapping_add(1)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut b = spawn_tile(spawn_tile(0, &mut rng), &mut rng);
        loop {
            let mut best_v = f32::NEG_INFINITY;
            let mut best_nb = 0u64;
            let mut found = false;
            for d in 0..4 {
                let (nb, _) = tbl.mv(b, d);
                if nb == b { continue; }
                found = true;
                if max_exp_u64(nb) >= 14 {
                    // Return the board right after the 16384 spawn!
                    return Some(spawn_tile(nb, &mut rng));
                }
                let v = eval_s0(&s0, nb);
                if v > best_v { best_v = v; best_nb = nb; }
            }
            if !found { return None; }
            b = spawn_tile(best_nb, &mut rng);
        }
    }).collect();

    let keep = boards.len().min(target);
    let mut f = File::create(out_path)?;
    for &b in &boards[..keep] {
        f.write_all(&b.to_le_bytes())?;
    }
    println!("Generated {} / {} 16384-entry boards (rate={:.1}%) -> {} in {:.2}s",
        keep, n_try, 100.0 * boards.len() as f64 / n_try as f64, out_path, t0.elapsed().as_secs_f64());
    Ok(())
}
