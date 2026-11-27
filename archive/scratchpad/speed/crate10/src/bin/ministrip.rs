//! ministrip R C G MOVES P4 PREFIX: exact solution of the game on a small R by C board (at most 12 cells), dense.
//! The tiles are 2 .. 2^(G-1); making the tile 2^G wins. MOVES is a subset of LRUD: a formation under rows of large
//! tiles is the board with U pressing against the large tiles and D forbidden (D would move them).
//! P4 is the chance that the new tile is a 4. State = digits in base G (cell i = row i / C, column i % C, 0 = empty).
//! Output: PREFIX.v (f32 per state: chance to make 2^G with best play, state to move) and PREFIX.m (u8 per state:
//! low nibble = the moves within 1e-6 of the best, high nibble = the legal moves; bits L R U D = 1 2 4 8).
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (r, c, g): (usize, usize, usize) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a[3].parse().unwrap());
    let allowed: Vec<bool> = "LRUD".chars().map(|ch| a[4].contains(ch)).collect(); let p4: f64 = a[5].parse().unwrap(); let p2 = 1.0 - p4; let prefix = &a[6];
    let n = r * c; assert!(n <= 12 && g >= 3 && g <= 12); let b = g as u64; let ns = b.pow(n as u32) as usize; assert!(ns < u32::MAX as usize);
    let pw: Vec<usize> = (0..n).map(|i| b.pow(i as u32) as usize).collect();
    // lines of cells for each direction, each line listed from the side the tiles move to
    let mut lines: Vec<Vec<Vec<usize>>> = Vec::new();
    for d in 0..4 { let mut ls = Vec::new();
        if d < 2 { for y in 0..r { let mut l: Vec<usize> = (0..c).map(|x| y * c + x).collect(); if d == 1 { l.reverse(); } ls.push(l); } }
        else { for x in 0..c { let mut l: Vec<usize> = (0..r).map(|y| y * c + x).collect(); if d == 3 { l.reverse(); } ls.push(l); } }
        lines.push(ls); }
    let decode = |mut s: usize| -> [u8; 12] { let mut t = [0u8; 12]; for i in 0..n { t[i] = (s % g) as u8; s /= g; } t };
    // move: (new state, won)
    let mv = |t: &[u8; 12], d: usize| -> (usize, bool, bool) { let mut o = [0u8; 12]; let mut won = false;
        for l in &lines[d] { let mut k = 0; let mut last = 0u8; let mut can = false;
            for &i in l { let v = t[i]; if v == 0 { continue; }
                if can && last == v { let nv = v + 1; if nv as usize == g { won = true; } o[l[k - 1]] = nv; can = false; last = 0; }
                else { o[l[k]] = v; k += 1; last = v; can = true; } } }
        let changed = (0..n).any(|i| o[i] != t[i]); let mut s = 0usize; if !won { for i in 0..n { s += o[i] as usize * pw[i]; } } (s, won, changed) };
    // layers by half-sum, descending
    let hmax = n * (1usize << (g - 2)); let half = |t: &[u8; 12]| -> usize { (0..n).map(|i| if t[i] == 0 { 0 } else { 1usize << (t[i] - 1) }).sum() };
    let hs: Vec<u32> = (0..ns).into_par_iter().map(|s| half(&decode(s)) as u32).collect();
    let mut cnt = vec![0usize; hmax + 2]; for &h in &hs { cnt[h as usize + 1] += 1; } for h in 0..=hmax { cnt[h + 1] += cnt[h]; }
    let mut order = vec![0u32; ns]; { let mut pos = cnt.clone(); for s in 0..ns { let h = hs[s] as usize; order[pos[h]] = s as u32; pos[h] += 1; } }
    drop(hs);
    let mut v = vec![0f32; ns]; let mut m = vec![0u8; ns];
    for h in (0..=hmax).rev() { let layer = &order[cnt[h]..cnt[h + 1]]; if layer.is_empty() { continue; }
        let res: Vec<(f32, u8)> = layer.par_iter().map(|&s| { let t = decode(s as usize); let mut vals = [-1f64; 4]; let mut best = 0f64; let mut legal = 0u8;
            for d in 0..4 { if !allowed[d] { continue; } let (a, won, changed) = mv(&t, d); if !changed { continue; } legal |= 1 << d;
                let val = if won { 1.0 } else { let ta = decode(a); let mut sum = 0f64; let mut ne = 0;
                    for j in 0..n { if ta[j] != 0 { continue; } ne += 1; sum += p2 * v[a + pw[j]] as f64; if g > 2 { sum += p4 * v[a + 2 * pw[j]] as f64; } }
                    if ne == 0 { 0.0 } else { sum / ne as f64 } };
                vals[d] = val; if val > best { best = val; } }
            let mut mk = 0u8; for d in 0..4 { if vals[d] >= 0.0 && vals[d] >= best - 1e-6 { mk |= 1 << d; } }
            (best as f32, mk | (legal << 4)) }).collect();
        for (i, &s) in layer.iter().enumerate() { v[s as usize] = res[i].0; m[s as usize] = res[i].1; } }
    // value from the empty board: one new tile on a random cell
    let mut st = 0f64; for j in 0..n { st += p2 * v[pw[j]] as f64 + p4 * v[2 * pw[j]] as f64; } st /= n as f64;
    println!("{r} by {c}, moves {}, build the {}, chance of a 4 {p4}: {ns} states, success from the empty board {st:.6} (failure {:.3e})", a[4], 1u64 << g, 1.0 - st);
    let bytes: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect(); std::fs::write(format!("{prefix}.v"), bytes).unwrap(); std::fs::write(format!("{prefix}.m"), &m).unwrap();
}
