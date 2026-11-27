//! relax: exact solution of the relaxed last rungs, any play, no network (MATH.md Lemma 122).
//! A board whose tiles 2^G and above are pairwise distinct: these k tiles are inert blocks X until two tiles
//! 2^(G-1) merge, and the 32768 needs that merge. The value is the largest probability, over all ways of playing
//! (the blocks may move), that this merge happens. It is an upper bound of P(32768) for every player.
//! State = positions of the k blocks (up to the 8 symmetries) x contents of the other n = 16 - k cells (base G).
//! Solved by layers of the tile sum of the small tiles (a move keeps it, a spawn adds 2 or 4).
//!   relax solve G K OUT          solve and write the table (f32, layers in order of the half-sum)
//!   relax test G K               small solve in the scratch file, compared with a direct recursion
//!   relax eval G K TABLE POOL [OUTFILE]   value of real boards (u64, exponents); boards off the model are skipped
//!   relax masks G K TABLE        value from an empty region with one random spawn, for every block layout
use rayon::prelude::*;
use std::collections::HashMap;
use std::fs::File;
use std::os::unix::fs::FileExt;
use std::time::Instant;

use g2048::relax::*;

/// boards of a pool to value during the solve: (half-sum, index in the layer) of each board on the model
struct Probe { name: String, at: Vec<Option<(usize, usize)>>, val: Vec<f32> }

fn place(geo: &Geo, b: u64) -> (usize, usize) {
    let (bp, r) = geo.canon_of(b); let c = geo.content(bp); let h = geo.hof[c] as usize;
    (h, r * geo.lists[h].len() + geo.pos[c] as usize)
}

/// Solve by layers. Without eps: the values (f32) go to OUT. With one or two eps: one nibble per state goes to
/// OUT.eEPS (bit d = move d is within EPS of the best), and no values are stored. The boards of the pools are valued
/// on the way (OUT.NAME.txt), and the value from an empty region is printed for every layout.
fn solve(geo: &Geo, out: &str, eps: &[f32], pools: &[String], u16out: bool) {
    assert!(eps.len() <= 2);
    let nc = geo.canon.len(); let t0 = Instant::now();
    let big = geo.lists.iter().map(|l| l.len()).max().unwrap(); let states: usize = nc * geo.pw[geo.n - 1] * geo.g;
    println!("G = {}, {} blocks, {} free cells: {} block layouts up to symmetry, {} states, largest layer {:.2} GB",
        geo.g, geo.k, geo.n, nc, states, (nc * big * 4) as f64 / 1e9);
    // OUT = none: nothing is stored, only the probes and the summary are computed
    let fv = if eps.is_empty() && out != "none" { Some(File::create(out).unwrap()) } else { None };
    let fm: Vec<File> = eps.iter().map(|e| File::create(format!("{out}.e{e}")).unwrap()).collect();
    let mut probes: Vec<Probe> = pools.iter().map(|p| {
        let boards: Vec<u64> = std::fs::read(p).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let at: Vec<Option<(usize, usize)>> = boards.iter().map(|&rb| to_blocks(rb, geo.g, geo.k).map(|b| place(geo, b))).collect();
        Probe { name: p.clone(), val: vec![-1.0; at.len()], at } }).collect();
    let (e0, e1) = (eps.first().copied().unwrap_or(0.0), eps.get(1).copied().unwrap_or(0.0));
    // G2048_RELAX_HALF=1: the two layers kept in memory are u16 (the large solves)
    let half = std::env::var("G2048_RELAX_HALF").is_ok();
    let (mut v1, mut v2): (Layer, Layer) = (Layer::empty(), Layer::empty()); let mut last = 0u64; let mut done = 0usize;
    for h in (0..=geo.hmax).rev() {
        let l = geo.lists[h].len();
        if l == 0 { v2 = std::mem::replace(&mut v1, Layer::empty()); continue; }
        let mut v0 = vec![0f32; nc * l];
        if eps.is_empty() {
            v0.par_chunks_mut(l).enumerate().for_each(|(r, ch)| { let m = geo.canon[r];
                for (p, o) in ch.iter_mut().enumerate() { *o = geo.value(geo.board(m, geo.lists[h][p] as usize), h, &v1, &v2); } });
            if fv.is_none() {
            } else if u16out {
                let q: Vec<u16> = v0.par_iter().map(|&x| (x * 65535.0).round() as u16).collect();
                let bytes = unsafe { std::slice::from_raw_parts(q.as_ptr() as *const u8, q.len() * 2) };
                fv.as_ref().unwrap().write_all_at(bytes, geo.off[h] / 2).unwrap();
            } else {
                let bytes = unsafe { std::slice::from_raw_parts(v0.as_ptr() as *const u8, v0.len() * 4) };
                fv.as_ref().unwrap().write_all_at(bytes, geo.off[h]).unwrap();
            }
        } else {
            let hl = (l + 1) / 2; let (mut m0, mut m1) = (vec![0u8; nc * hl], vec![0u8; nc * hl]);
            v0.par_chunks_mut(l).zip(m0.par_chunks_mut(hl)).zip(m1.par_chunks_mut(hl)).enumerate().for_each(|(r, ((ch, c0), c1))| { let m = geo.canon[r];
                for p in 0..l { let vs = geo.values4(geo.board(m, geo.lists[h][p] as usize), h, &v1, &v2);
                    let best = vs.iter().cloned().fold(0f32, f32::max); ch[p] = best;
                    let (mut n0, mut n1) = (0u8, 0u8);
                    for d in 0..4 { if vs[d] >= 0.0 { if vs[d] >= best - e0 { n0 |= 1 << d; } if vs[d] >= best - e1 { n1 |= 1 << d; } } }
                    c0[p / 2] |= n0 << (4 * (p & 1)); c1[p / 2] |= n1 << (4 * (p & 1)); } });
            fm[0].write_all_at(&m0, geo.moff[h]).unwrap(); if fm.len() > 1 { fm[1].write_all_at(&m1, geo.moff[h]).unwrap(); }
        }
        for pr in probes.iter_mut() { for (i, a) in pr.at.iter().enumerate() { if let Some((hh, idx)) = a { if *hh == h { pr.val[i] = v0[*idx]; } } } }
        if h == 0 {
            // value from an empty region with one random spawn, for every layout: v1 and v2 are the layers 1 and 2
            let v: Vec<(f64, usize)> = geo.canon.iter().map(|&m| { let b = geo.board(m, 0); let mut s = 0f64;
                for i in 0..16 { if m >> i & 1 != 0 { continue; }
                    s += 0.9 * v1.at(place(geo, b | 1 << (4 * i)).1) as f64 + 0.1 * v2.at(place(geo, b | 2 << (4 * i)).1) as f64; }
                (s / geo.n as f64, m) }).collect();
            summary(geo, v);
        }
        done += nc * l; v2 = std::mem::replace(&mut v1, Layer::new(v0, half));
        let t = t0.elapsed().as_secs();
        if t >= last + 60 || h == 0 { last = t; println!("  half-sum {h} done, {:.1}% of the states, {t} s", 100.0 * done as f64 / states as f64); }
    }
    println!("solved in {} s, wrote {out}{}", t0.elapsed().as_secs(), eps.iter().map(|e| format!(" .e{e}")).collect::<String>());
    for pr in &probes {
        let ok: Vec<f32> = pr.val.iter().zip(&pr.at).filter(|x| x.1.is_some()).map(|x| *x.0).collect();
        let mut s = ok.clone(); s.sort_by(|x, y| x.partial_cmp(y).unwrap());
        let q = |p: f64| if s.is_empty() { 0.0 } else { s[((s.len() - 1) as f64 * p) as usize] };
        let base = std::path::Path::new(&pr.name).file_stem().unwrap().to_string_lossy().to_string();
        println!("pool {base}: {} boards, {} on the model: mean value {:.5}, 10% {:.4}, median {:.4}, 90% {:.4}, largest {:.4}",
            pr.at.len(), ok.len(), ok.iter().map(|&x| x as f64).sum::<f64>() / ok.len().max(1) as f64, q(0.1), q(0.5), q(0.9), q(1.0));
        std::fs::write(format!("{}.{base}.txt", if out == "none" { format!("eval/relax_{}_{}", geo.g, geo.k) } else { out.to_string() }), pr.val.iter().enumerate().map(|(i, v)| format!("{i} {v}\n")).collect::<String>()).unwrap();
    }
}

fn draw(m: usize) -> String { (0..4).map(|r| (0..4).map(|c| if m >> (4 * r + c) & 1 != 0 { 'X' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("/") }

fn masks(geo: &Geo, table: &str) {
    let f = File::open(table).unwrap();
    summary(geo, geo.canon.par_iter().map(|&m| (geo.start(&f, m), m)).collect());
}

fn summary(geo: &Geo, mut v: Vec<(f64, usize)>) {
    v.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let q = |p: f64| v[((v.len() - 1) as f64 * p) as usize].0;
    println!("value from an empty region with one random spawn, over the {} block layouts: best {:.5}, 10% {:.5}, median {:.5}, 90% {:.5}, worst {:.5}",
        v.len(), q(0.0), q(0.1), q(0.5), q(0.9), q(1.0));
    for (i, (x, m)) in v.iter().enumerate() { if i < 12 || i + 4 >= v.len() { println!("  {:5} {:.5} {}", i + 1, x, draw(*m)); } }
    // the layouts that a snake makes: the first k cells in reading order, and in snake order
    let snake = [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12];
    let (mut a, mut b) = (0usize, 0usize); for i in 0..geo.k { a |= 1 << i; b |= 1 << snake[i]; }
    for (name, m) in [("rows", a), ("snake", b)] { let t = geo.sym[m] as usize; let mut cm = 0; for i in 0..16 { if m >> i & 1 != 0 { cm |= 1 << geo.perm[t][i]; } }
        let i = v.iter().position(|e| e.1 == cm).unwrap(); println!("  {name} layout {} : place {} of {}, {:.5}", draw(m), i + 1, v.len(), v[i].0); }
}

fn brute(geo: &Geo, b: u64, memo: &mut HashMap<u64, f32>) -> f32 {
    if let Some(v) = memo.get(&b) { return *v; }
    let mut best = 0f32;
    for d in 0..4 { let (a, win) = geo.mv(b, d); if a == b { continue; } if win { let w = geo.goal_value(a); if w > best { best = w; } continue; }
        let (mut s, mut ne) = (0f64, 0);
        for i in 0..16 { if (a >> (4 * i)) & 15 == 0 { ne += 1;
            s += 0.9 * brute(geo, a | 1 << (4 * i), memo) as f64 + 0.1 * brute(geo, a | 2 << (4 * i), memo) as f64; } }
        let v = (s / ne as f64) as f32; if v > best { best = v; } }
    memo.insert(b, best); best
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (g, k): (usize, usize) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let mut geo = Geo::new(g, k);
    // --dirty W: a goal merge that is not clean (Geo::clean) is worth W instead of 1
    if let Some(i) = a.iter().position(|x| x == "--dirty") { geo.dirty = a[i + 1].parse().unwrap(); assert!(k >= 4); }
    // --tfree: with --dirty, a goal merge is clean when the blocks are home, wherever the new tile is
    geo.tfree = a.iter().any(|x| x == "--tfree");
    match a[1].as_str() {
        "solve" => {
            let opts = |k: &str| -> Vec<String> { a.iter().enumerate().filter(|(_, x)| *x == k).map(|(i, _)| a[i + 1].clone()).collect() };
            let eps: Vec<f32> = opts("--mask").iter().map(|x| x.parse().unwrap()).collect();
            solve(&geo, &a[4], &eps, &opts("--probe"), a.iter().any(|x| x == "--u16"));
        }
        "masks" => { geo.set_format(&File::open(&a[4]).unwrap()); masks(&geo, &a[4]) }
        "test" => {
            let path = format!("{}/relax_test_{g}_{k}.bin", std::env::var("SCRATCH").unwrap_or("/tmp".into()));
            // the u16 format first: the largest difference must be near 1 / 131070
            solve(&geo, &path, &[], &[], true); let f = File::open(&path).unwrap(); geo.set_format(&f);
            { let (mut memo, mut worst, mut rng) = (HashMap::new(), 0f32, 0x2545F4914F6CDD1Du64);
              for _ in 0..100 { let mut b = 0u64; let mut placed = 0;
                  while placed < k + 2 { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; let i = (rng % 16) as usize; if (b >> (4 * i)) & 15 == 0 { b |= (if placed < k { X } else { 1 }) << (4 * i); placed += 1; } }
                  let d = (geo.lookup(&f, b) - brute(&geo, b, &mut memo)).abs(); if d > worst { worst = d; } }
              println!("test: u16 table against the recursion on 100 boards: largest difference {worst:.2e}"); }
            geo.vb = 4;
            solve(&geo, &path, &[], &[], false); let f = File::open(&path).unwrap();
            // the mask format: the stored near-best moves against the direct recursion, through `allowed`
            solve(&geo, &path, &[1e-6, 0.05], &[], false);
            let (fa, fb) = (File::open(format!("{path}.e0.000001")).unwrap(), File::open(format!("{path}.e0.05")).unwrap());
            let (mut mbad, mut mcnt) = (0, 0);
            let mut memo = HashMap::new(); let (mut worst, mut cnt, mut sum, mut rng) = (0f32, 0, 0f64, 0x9E3779B97F4A7C15u64);
            let mut next = || { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; rng };
            for _ in 0..400 {
                // a random layout of the blocks and one to three random small tiles
                let mut b = 0u64; let mut placed = 0; while placed < k { let i = (next() % 16) as usize; if (b >> (4 * i)) & 15 == 0 { b |= X << (4 * i); placed += 1; } }
                let nt = 1 + next() % 3; let mut put = 0; while put < nt.min(geo.n as u64) { let i = (next() % 16) as usize; if (b >> (4 * i)) & 15 == 0 { b |= (1 + next() % (g as u64 - 1)) << (4 * i); put += 1; } }
                let (x, y) = (geo.lookup(&f, b), brute(&geo, b, &mut memo)); let d = (x - y).abs(); if d > worst { worst = d; } cnt += 1; sum += y as f64;
                // value of each move by the recursion
                let mut bv = [-1f64; 4];
                for dd in 0..4 { let (z, win) = geo.mv(b, dd); if z == b { continue; } if win { bv[dd] = geo.goal_value(z) as f64; continue; }
                    let (mut sm, mut ne) = (0f64, 0);
                    for i in 0..16 { if (z >> (4 * i)) & 15 == 0 { ne += 1; sm += 0.9 * brute(&geo, z | 1 << (4 * i), &mut memo) as f64 + 0.1 * brute(&geo, z | 2 << (4 * i), &mut memo) as f64; } }
                    bv[dd] = sm / ne as f64; }
                let best = bv.iter().cloned().fold(0f64, f64::max);
                for (ff, e) in [(&fa, 1e-6f64), (&fb, 0.05f64)] { let al = geo.allowed(ff, b);
                    for dd in 0..4 { if bv[dd] < 0.0 { if al[dd] { mbad += 1; } continue; }
                        if (bv[dd] - (best - e)).abs() < 1e-5 { continue; }
                        mcnt += 1; if al[dd] != (bv[dd] >= best - e) { mbad += 1; } } }
            }
            println!("test: near-best moves of the mask files against the recursion: {mbad} wrong of {mcnt}");
            std::fs::remove_file(format!("{path}.e0.000001")).ok(); std::fs::remove_file(format!("{path}.e0.05")).ok();
            println!("test: {cnt} random boards, table against the direct recursion: largest difference {worst:.2e}, mean value {:.5}, {} boards in the recursion", sum / cnt as f64, memo.len());
            std::fs::remove_file(&path).ok();
        }
        "eval" => {
            let f = File::open(&a[4]).unwrap(); geo.set_format(&f);
            let pool: Vec<u64> = std::fs::read(&a[5]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
            let vals: Vec<Option<f32>> = pool.par_iter().map(|&rb| {
                to_blocks(rb, g, k).map(|b| geo.lookup(&f, b)) }).collect();
            let ok: Vec<f32> = vals.iter().flatten().cloned().collect();
            let mean = ok.iter().map(|&x| x as f64).sum::<f64>() / ok.len().max(1) as f64;
            let mut s = ok.clone(); s.sort_by(|x, y| x.partial_cmp(y).unwrap());
            let q = |p: f64| if s.is_empty() { 0.0 } else { s[((s.len() - 1) as f64 * p) as usize] };
            println!("{} boards, {} on the model (k = {k} distinct tiles of 2^{g} and above): mean bound {:.5}, 10% {:.4}, median {:.4}, 90% {:.4}, share with bound 1: {:.4}",
                pool.len(), ok.len(), mean, q(0.1), q(0.5), q(0.9), ok.iter().filter(|&&x| x > 0.99999).count() as f64 / ok.len().max(1) as f64);
            if a.len() > 6 { let mut o = String::new(); for (i, v) in vals.iter().enumerate() { o += &format!("{i} {}\n", v.map_or(-1.0, |x| x)); } std::fs::write(&a[6], o).unwrap(); }
        }
        "layer" => {
            // relax layer G K TABLE H...: the values of the boards to move of the layers H (half-sum of the small tiles)
            let f = File::open(&a[4]).unwrap(); geo.set_format(&f); assert_eq!(geo.vb, 4);
            for hs in &a[5..] { let h: usize = hs.parse().unwrap(); let n = geo.canon.len() * geo.lists[h].len();
                let mut v = vec![0f32; n]; f.read_exact_at(unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr() as *mut u8, n * 4) }, geo.off[h]).unwrap();
                let alive: Vec<f32> = v.iter().cloned().filter(|&x| x > 0.0).collect();
                let mx = v.iter().cloned().fold(0f32, f32::max); let (bi, _) = v.iter().enumerate().fold((0, 0f32), |m, (i, &x)| if x > m.1 { (i, x) } else { m });
                let b = geo.board(geo.canon[bi / geo.lists[h].len()], geo.lists[h][bi % geo.lists[h].len()] as usize);
                println!("half-sum {h}: {n} boards to move, {} with a value above 0, largest value {mx:.5}, mean {:.5} | a best board (f = block): {}", alive.len(),
                    alive.iter().map(|&x| x as f64).sum::<f64>() / alive.len().max(1) as f64, (0..4).map(|r| format!("{:04x}", (b >> (16 * r)) & 0xFFFF).chars().rev().collect::<String>()).collect::<Vec<_>>().join("/")); }
        }
        _ => panic!("relax solve|test|eval|masks"),
    }
}
