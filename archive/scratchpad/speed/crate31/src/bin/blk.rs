//! blk: fast exact solver of the blocks game (the game of minifree.rs: R rows by 4 columns, K anonymous blocks
//! that slide and never merge, the other cells hold tiles below 2^G, a win is the creation of a tile 2^G).
//!   blk ROWS G K [--only LAYOUT,LAYOUT,...] [--sym] [--size] [--probe POOL [VALUES_OUT]] [--maskout DIR [--eps E]]
//! --maskout DIR: a table of four bits per state, the moves within E (2e-4) of the best one, for `luck --blkmask DIR`.
//! --sym (4 rows, all layouts): one layout per class of the 8 symmetries; a board is turned onto it after each move.
//! With --only (layouts written like XXXX/XX../..../....) the blocks may only take the listed layouts: a move that
//! leaves them is worth 0. One layout = frozen blocks.
//! --probe (4 rows): POOL holds real boards (u64, four bits per cell). The tiles of 2^G and more are the blocks. Each
//! board is turned by the 8 symmetries until its blocks sit on a listed layout, and its exact value is printed (mean
//! over the pool, and one line per board in VALUES_OUT). This is the best possible probability to make a second
//! tile 2^G from that board when the large tiles may only use the listed layouts.
//! Three ideas make it fast (MATH.md Proposition 134):
//! 1. Two passes per layer. A(a) = mean over the spawns of the next values, for every board seen as an afterstate,
//!    then V(s) = max over the moves of A(move(s)): one read per move in place of one per move and spawn.
//! 2. A state is (content, layout): the content is the string of the free tiles in reading order, the layout is
//!    the set of block cells. A spawn changes the content and never the layout, and its place in the content does
//!    not depend on the layout. With the layout as the innermost index, pass A is a sum of whole rows:
//!    A[p] = (1/e) * sum over the empty places j of 0.9 * V1[p1(j)] + 0.1 * V2[p2(j)], a plain vector operation.
//! 3. Boards are built and read with pdep and pext (one instruction each), moves are table lookups per line, and a
//!    content is ranked inside its layer by chunks of four tiles (nested classes of the half-sum, no table of all
//!    contents).
use g2048::blkt::*;
use rayon::prelude::*;
use std::arch::x86_64::_pext_u64;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (rows, g, k): (usize, usize, usize) = (a[1].parse().unwrap(), a[2].parse().unwrap(), a[3].parse().unwrap());
    let only: Option<Vec<u32>> = a.iter().position(|s| s == "--only").map(|i| a[i + 1].split(',').map(|l| { let mut m = 0u32;
        for (r, row) in l.split('/').enumerate() { for (c, ch) in row.chars().enumerate() { if ch == 'X' { m |= 1 << (4 * r + c); } } } m }).collect());
    let listed = only.is_some();
    let t0 = std::time::Instant::now(); let mut x = Blk::new(rows, g, k, only, a.iter().any(|s| s == "--sym")); let nl = x.nl;
    // --home LAYOUT [--near R,C] [--away V]: the win counts only if the blocks stand on LAYOUT (any turn) when the tile 2^G is
    // made, and, with --near, if the new tile touches the cell R,C (row, column from 0) of that layout; otherwise V (default 0)
    if let Some(i) = a.iter().position(|s| s == "--home") { let mut hm = 0u32; for (r, row) in a[i + 1].split('/').enumerate() { for (c, ch) in row.chars().enumerate() { if ch == 'X' { hm |= 1 << (4 * r + c); } } }
        assert!(hm.count_ones() as usize == k);
        let near: u32 = match a.iter().position(|s| s == "--near") { Some(j) => { let q: Vec<i32> = a[j + 1].split(',').map(|v| v.parse().unwrap()).collect(); let mut nm = 0u32;
            for (dr, dc) in [(0, 1), (0, -1), (1, 0), (-1, 0)] { let (r, c) = (q[0] + dr, q[1] + dc); if r >= 0 && r < 4 && c >= 0 && c < 4 && hm >> (4 * r + c) & 1 == 0 { nm |= 1 << (4 * r + c); } } nm }, None => !hm & 0xFFFF };
        let away: f32 = a.iter().position(|s| s == "--away").map_or(0.0, |j| a[j + 1].parse().unwrap()); x.set_home(hm, near, away);
        println!("home condition: blocks on {} (any turn), new tile on one of {} cells, otherwise {}", a[i + 1], near.count_ones(), away); }
    let states: u64 = (0..=x.hmax).map(|h| x.len(h) as u64).sum::<u64>() * nl as u64;
    println!("{} rows, G = {}, {} blocks, {} free cells, {} layouts, {} states, largest layer {:.2} GB of values", rows, g, k, x.n, nl, states,
        (0..=x.hmax).map(|h| x.len(h)).max().unwrap() as f64 * nl as f64 * 4e-9);
    // probes: (half-sum, layout, content) of each real board that fits a listed layout
    let ppos = a.iter().position(|s| s == "--probe");
    let pool: Vec<u64> = ppos.map_or(Vec::new(), |i| std::fs::read(&a[i + 1]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0).collect());
    let mut probes: Vec<(usize, usize, u64, u64, usize)> = Vec::new();
    if ppos.is_some() { assert!(rows == 4);
        for &b in &pool { for s in 0..8 { let sb = sym(b, s); let (mut mask, mut bb, mut h) = (0u32, 0u64, 0usize);
            for i in 0..16 { let e = ((sb >> (4 * i)) & 15) as usize; if e >= g { mask |= 1 << i; bb |= X << (4 * i); } else { bb |= (e as u64) << (4 * i); h += hv(e); } }
            if mask.count_ones() as usize == k && x.lidx[mask as usize] != u32::MAX && x.masks[x.lidx[mask as usize] as usize] == mask { let l = x.lidx[mask as usize] as usize; probes.push((h, l, unsafe { _pext_u64(bb, x.fm[l]) }, b, s)); break; } } }
        println!("probe: {} of {} boards fit a listed layout", probes.len(), pool.len()); }
    let maskout: Option<String> = a.iter().position(|s| s == "--maskout").map(|i| a[i + 1].clone()); let meps: f32 = a.iter().position(|s| s == "--eps").map_or(2e-4, |i| a[i + 1].parse().unwrap()); let mut advised = 0u64;
    if let Some(dir) = &maskout { assert!(rows == 4 && !listed); std::fs::create_dir_all(dir).unwrap();
        std::fs::write(format!("{dir}/meta.txt"), format!("{rows} {g} {k} {} {nl} {meps}\n", a.iter().any(|s| s == "--sym") as u8)).unwrap(); }
    let mut pv = vec![0f32; probes.len()]; let mut pm = vec![[-1f32; 4]; probes.len()];
    if a.iter().any(|s| s == "--size") { return; }
    let (mut v1, mut v2): (Vec<f32>, Vec<f32>) = (Vec::new(), Vec::new()); let (mut ta, mut tv, mut done, mut last) = (0f64, 0f64, 0u64, 0u64);
    for h in (1..=x.hmax).rev() {
        if x.len(h) == 0 { v2 = std::mem::take(&mut v1); continue; }
        let t = std::time::Instant::now(); let av = x.pass_a(h, &v1, &v2); ta += t.elapsed().as_secs_f64(); v2 = Vec::new();
        let t = std::time::Instant::now(); let (v0, mk) = x.pass_v(h, &av, maskout.as_ref().map(|_| meps)); tv += t.elapsed().as_secs_f64();
        if let Some(dir) = &maskout { let mut o = vec![0u8; (mk.len() + 1) / 2]; o.par_iter_mut().enumerate().for_each(|(i, y)| { *y = mk[2 * i] | if 2 * i + 1 < mk.len() { mk[2 * i + 1] << 4 } else { 0 }; });
            advised += mk.par_iter().filter(|&&m| m != 0).count() as u64; std::fs::write(format!("{dir}/L{h}.bin"), &o).unwrap(); }
        for (i, &(ph, l, c, _, _)) in probes.iter().enumerate() { if ph == h { pv[i] = v0[x.rank(h, c) * nl + l]; pm[i] = x.moves(h, &av, l, c); } }
        done += (x.len(h) * nl) as u64; drop(av); v2 = std::mem::replace(&mut v1, v0);
        let s = t0.elapsed().as_secs(); if s >= last + 60 { last = s; println!("  half-sum {h}, {:.1}% of the states, {s} s", 100.0 * done as f64 / states as f64); }
    }
    // v1 = layer 1, v2 = layer 2
    let start = |l: usize| -> f64 { (0..x.n).map(|j| 0.9 * v1[x.rank(1, 1 << (4 * j)) * nl + l] as f64 + 0.1 * v2[x.rank(2, 2 << (4 * j)) * nl + l] as f64).sum::<f64>() / x.n as f64 };
    let mut v: Vec<(f64, usize)> = (0..nl).map(|l| (start(l), l)).collect(); v.sort_by(|p, q| q.0.partial_cmp(&p.0).unwrap());
    let el = t0.elapsed().as_secs_f64();
    println!("solved in {:.0} s ({:.0} s pass A, {:.0} s pass V), {:.2e} states per second", el, ta, tv, states as f64 / el);
    if maskout.is_some() { println!("mask table: {advised} states with advice ({:.2}% of all), eps {meps}", 100.0 * advised as f64 / states as f64); }
    println!("value from the empty region with one spawn, by layout of the blocks: best {:.5}, median {:.5}, worst {:.5}", v[0].0, v[nl / 2].0, v[nl - 1].0);
    let show = |m: u32| (0..rows).map(|r| (0..4).map(|c| if m >> (4 * r + c) & 1 == 1 { 'X' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("/");
    for (val, l) in v.iter().take(if listed { 40 } else { 12 }) { println!("   {:.5}  {}", val, show(x.masks[*l])); }
    if !probes.is_empty() { let mut sv = pv.clone(); sv.sort_by(|p, q| p.partial_cmp(q).unwrap()); let n = sv.len();
        println!("probe: mean value {:.5} over {} boards (all {} boards, the others at 0: {:.5}) | lowest {:.4}, tenth {:.4}, median {:.4}, highest {:.4}", sv.iter().map(|&v| v as f64).sum::<f64>() / n as f64, n, pool.len(),
            sv.iter().map(|&v| v as f64).sum::<f64>() / pool.len() as f64, sv[0], sv[n / 10], sv[n / 2], sv[n - 1]);
        for l in 0..nl { let w: Vec<f32> = probes.iter().zip(&pv).filter(|(p, _)| p.1 == l).map(|(_, &v)| v).collect(); if !w.is_empty() { println!("   {}  {} boards, mean {:.5}", show(x.masks[l]), w.len(), w.iter().map(|&v| v as f64).sum::<f64>() / w.len() as f64); } }
        if let Some(f) = ppos.and_then(|i| a.get(i + 2)).filter(|f| !f.starts_with("--")) { use std::io::Write; let mut o = std::io::BufWriter::new(std::fs::File::create(f).unwrap());
            for ((p, v), m) in probes.iter().zip(&pv).zip(&pm) { writeln!(o, "{:016x} {:.6} {:.6} {:.6} {:.6} {:.6} {}", p.3, v, m[0], m[1], m[2], m[3], p.4).unwrap(); } } }
    let rowm: u32 = (1 << k.min(4)) - 1; if k <= 4 && !listed { let l = x.lidx[rowm as usize] as usize; println!("   row of blocks {}  {:.5}  (rank {} of {})", show(rowm), start(l), v.iter().position(|p| p.1 == l).unwrap() + 1, nl); }
}
