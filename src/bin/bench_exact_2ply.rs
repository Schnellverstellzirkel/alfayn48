// 15-second ground-truth sanity check: exact combo_ga (S0 8*14^6 + S1 8*15^6) at 0.5-ply, 1.5-ply, 2.5-ply!
use anyhow::Result;
use g2048::sro::{canon_board, map_move_mask_from_canon, Vht2Table};
use rayon::prelude::*;
use std::fs::File;
use std::io::Read;
use std::time::Instant;

const PATS: [[usize; 6]; 8] = [
    [0, 1, 2, 4, 5, 6], [4, 5, 6, 7, 8, 9], [0, 1, 2, 3, 4, 5], [2, 3, 4, 5, 6, 9],
    [0, 1, 2, 5, 9, 10], [3, 4, 5, 6, 7, 8], [1, 3, 4, 5, 6, 7], [0, 1, 4, 8, 9, 10],
];
const N14: usize = 7_529_536;
const N15: usize = 11_390_625;
const POW14: [usize; 6] = [1, 14, 196, 2744, 38416, 537824];
const POW15: [usize; 6] = [1, 15, 225, 3375, 50625, 759375];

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
fn eval_v3(s0: &[f32], s1: &[f32], s2: &[f32], b: u64) -> f32 {
    let mut mx = 0u32;
    let mut sm = 0u32;
    for i in 0..16 {
        let e = ((b >> (4 * i)) & 0xF) as u32;
        if e > mx { mx = e; }
        if e > 0 { sm += 1u32 << e; }
    }
    let st = if mx >= 14 { if sm >= 28672 { 2 } else { 1 } } else { 0 };
    let sb = syms(b);
    let mut acc = 0.0f32;
    let tbl = if st == 0 { s0 } else if st == 1 { s1 } else { s2 };
    for pat in 0..8 {
        let pt = &PATS[pat]; let o = pat * (1usize << 24);
        for s in 0..8 {
            let bs = sb[s];
            let k = (((bs>>(4*pt[0]))&0xF) as usize)
                | ((((bs>>(4*pt[1]))&0xF) as usize) << 4)
                | ((((bs>>(4*pt[2]))&0xF) as usize) << 8)
                | ((((bs>>(4*pt[3]))&0xF) as usize) << 12)
                | ((((bs>>(4*pt[4]))&0xF) as usize) << 16)
                | ((((bs>>(4*pt[5]))&0xF) as usize) << 20);
            acc += unsafe { *tbl.get_unchecked(o + k) };
        }
    }
    acc
}

fn search_after3(s0: &[f32], s1: &[f32], s2: &[f32], vht: &Vht2Table, t: &Tables, a: u64, depth: usize, wink: f32) -> f32 {
    if max_exp_u64(a) >= 15 { return wink; }
    if depth == 0 { return eval_v3(s0, s1, s2, a); }
    let mut sum = 0.0f32; let mut ne = 0;
    for c in 0..16 {
        if ((a >> (4 * c)) & 0xF) != 0 { continue; }
        ne += 1;
        for &(tile, p) in &[(1u64, 0.9f32), (2u64, 0.1f32)] {
            let b = a | (tile << (4 * c));
            let mut sm = 0u32;
            for i in 0..16 { let e = ((b >> (4 * i)) & 0xF) as u32; if e > 0 { sm += 1u32 << e; } }
            if sm >= 32384 {
                if let Some((_, _, ls)) = vht.lookup(b) {
                    sum += p * (ls.exp() * wink);
                    continue;
                }
            }
            let mut best = 0.0f32;
            let mut any = false;
            for d in 0..4 {
                let (nb, r) = t.mv(b, d);
                if nb == b { continue; }
                let q = (r as f32) + search_after3(s0, s1, s2, vht, t, nb, depth - 1, wink);
                if !any || q > best { best = q; any = true; }
            }
            sum += p * best;
        }
    }
    if ne == 0 { 0.0 } else { sum / (ne as f32) }
}

fn main() -> Result<()> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "/mnt/steamlibrary/alfayn_rg/checkpoints/omega_3s_exact_vht2_ema.bin".into());
    let raw = std::fs::read(&path)?;
    let f32s: &[f32] = unsafe { std::slice::from_raw_parts(raw.as_ptr() as *const f32, raw.len() / 4) };
    let st_len = 8 * (1usize << 24);
    let s0 = &f32s[0 .. st_len];
    let s1 = &f32s[st_len .. 2 * st_len];
    let s2 = if f32s.len() >= 3 * st_len { &f32s[2 * st_len .. 3 * st_len] } else { s1 };
    let vht = Vht2Table::open_file("weights/rg32k_frontiers.vht2")?;
    let tables = Tables::new();
    let wink: f32 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(300_000.0);
    for &(label, n_games, mode) in &[
        ("EXACT FP32 1.5-PLY + 730M VHT2 (128g)", 128usize, 1usize),
    ] {
        let t0 = Instant::now();
        let res: Vec<(u32, u32, u32)> = (0..n_games).into_par_iter().map(|gid| {
            let mut rng = 0x9E37_79B9_7F4A_7C15u64 ^ ((gid as u64 + 1).wrapping_mul(0xBF58_476D_1CE4_E5B9));
            let mut b = spawn_tile(spawn_tile(0, &mut rng), &mut rng);
            let mut sc = 0u32;
            loop {
                let me = max_exp_u64(b);
                if me >= 15 { break; }
                let mut sm = 0u32; let mut ne = 0;
                for i in 0..16 { let e = ((b >> (4 * i)) & 0xF) as u32; if e == 0 { ne += 1; } else { sm += 1 << e; } }
                let mut cand_mask = 0xFu8;
                if sm >= 32384 {
                    if let Some((_, cmask, _)) = vht.lookup(b) {
                        let om = map_move_mask_from_canon(b, cmask);
                        if om != 0 {
                            if om.count_ones() == 1 {
                                let d = om.trailing_zeros() as usize;
                                let (nb, r) = tables.mv(b, d);
                                if nb != b { sc += r; b = spawn_tile(nb, &mut rng); continue; }
                            }
                            cand_mask = om;
                        }
                    }
                }
                let d_cur = if mode == 1 { 1 } else if ne >= 5 && sm < 28672 { 1 } else if ne >= 3 { 2 } else { 3 };
                let mut best_d = 4usize; let mut best_q = f32::NEG_INFINITY; let mut best_nb = 0u64; let mut best_r = 0u32;
                for d in 0..4 {
                    if ((cand_mask >> d) & 1) == 0 { continue; }
                    let (nb, r) = tables.mv(b, d);
                    if nb == b { continue; }
                    let q = (r as f32) + search_after3(s0, s1, s2, &vht, &tables, nb, d_cur, wink);
                    if q > best_q { best_q = q; best_d = d; best_nb = nb; best_r = r; }
                }
                if best_d == 4 { break; }
                sc += best_r;
                b = spawn_tile(best_nb, &mut rng);
            }
            let mut mx = 0u32; let mut sm = 0u32;
            for i in 0..16 { let e = ((b >> (4 * i)) & 0xF) as u32; if e > 0 { sm += 1 << e; if e > mx { mx = e; } } }
            (mx, sm, sc)
        }).collect();
        let n = n_games as f64;
        let p16 = res.iter().filter(|x| x.0 >= 14).count() as f64 * 100.0 / n;
        let p28 = res.iter().filter(|x| x.1 >= 28672).count() as f64 * 100.0 / n;
        let p30 = res.iter().filter(|x| x.1 >= 30720).count() as f64 * 100.0 / n;
        let p31 = res.iter().filter(|x| x.1 >= 31744).count() as f64 * 100.0 / n;
        let p32 = res.iter().filter(|x| x.0 >= 15).count() as f64 * 100.0 / n;
        let mean_sc = res.iter().map(|x| x.2 as f64).sum::<f64>() / n;
        println!("[{label}] ({:.1}s): 16k={p16:.1}% 28.6k={p28:.1}% 30.7k={p30:.1}% 31.7k={p31:.1}% 32k={p32:.1}% sc={mean_sc:.0}", t0.elapsed().as_secs_f64());
        let mut d_sums: Vec<u32> = res.iter().filter(|x| x.0 < 15 && x.1 >= 31744).map(|x| x.1).collect();
        d_sums.sort();
        println!("  deaths >=31744 sums: {:?}", d_sums);
    }
    Ok(())
}
