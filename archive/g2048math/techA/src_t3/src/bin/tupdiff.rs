//! tupdiff NET PAIRS (techniques agent A, 2026-11-25; coordinator: "which f94 tuples differ most between the two afterstates").
//! PAIRS lines: HEX_A HEX_B [rest kept]. For each pair prints vA vB and the 64 tuple terms of A minus B (symmetry s outer,
//! pattern p inner, as Net::v sums them), then nothing else. The first line printed lists, for each of the 64 (s, p), the
//! board cells that term reads (the cells of pattern p seen through symmetry s), as hex digits.
use g2048::net::*; use std::io::{BufRead, Write};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let n = Net::load(&a[1], "8x6"); assert!(n.fast8);
    let ident: u64 = (0..16u64).map(|i| i << (4 * i)).sum();
    let mut head = String::new();
    for x in syms(ident) { for p in 0..8 { let cs: String = PATS_8X6[p].chars().map(|c| { let k = c.to_digit(16).unwrap() as u64; format!("{:x}", (x >> (4 * k)) & 15) }).collect(); head.push_str(&cs); head.push(' '); } }
    let out = std::io::stdout(); let mut o = std::io::BufWriter::new(out.lock()); writeln!(o, "{}", head.trim_end()).unwrap();
    let terms = |b0: u64| -> (f32, [f32; 64]) {
        let b = if n.downgrade { downgrade(b0) } else { b0 }; let base = n.stage_base(b); let sh = n.fsh(); let mut t = [0f32; 64]; let mut v = 0f32;
        for (s, x) in syms(b).iter().enumerate() { let i = idx8(*x); for p in 0..8 { let w = n.w[base + ((p << 24) | (i[p] ^ (i[p] >> sh)))]; t[8 * s + p] = w; v += w; } }
        (v, t) };
    if std::env::var("TUP_PLY").is_ok() {
        // TUP_PLY=1: for each afterstate of the pair, every spawn (cell, 2 or 4) with the best reply's f94 value (0 when no move
        // is legal), as cell:tile:value, then the expectation (0.9/0.1 by tile, uniform by cell). Line: A ... | B ... | eA eB
        let t = g2048::board::Tables::new();
        let ply = |x: u64, o: &mut std::io::BufWriter<std::io::StdoutLock>| -> f64 {
            let emp: Vec<usize> = (0..16).filter(|&i| (x >> (4 * i)) & 15 == 0).collect(); let mut e = 0f64;
            for &i in &emp { for (k, pk) in [(1u64, 0.9f64), (2, 0.1)] { let b = x | (k << (4 * i)); let mut best = f32::NEG_INFINITY;
                for d in 0..4 { let (z, _) = t.mv(b, d); if z != b { let v = n.v(z) + t.mv(b, d).1 as f32; if v > best { best = v; } } }
                if best == f32::NEG_INFINITY { best = 0.0; } write!(o, " {i:x}:{}:{:.0}", 1u32 << k, best).unwrap(); e += pk * best as f64 / emp.len() as f64; } }
            e };
        for l in std::io::stdin().lock().lines() { let l = l.unwrap(); let f: Vec<&str> = l.split_whitespace().collect(); if f.len() < 2 { continue; }
            let (xa, xb) = (u64::from_str_radix(f[0], 16).unwrap(), u64::from_str_radix(f[1], 16).unwrap());
            write!(o, "A").unwrap(); let ea = ply(xa, &mut o); write!(o, " | B").unwrap(); let eb = ply(xb, &mut o); writeln!(o, " | {ea:.0} {eb:.0}").unwrap(); }
        return;
    }
    for l in std::io::stdin().lock().lines() { let l = l.unwrap(); let f: Vec<&str> = l.split_whitespace().collect(); if f.len() < 2 { continue; }
        let (xa, xb) = (u64::from_str_radix(f[0], 16).unwrap(), u64::from_str_radix(f[1], 16).unwrap());
        let (va, ta) = terms(xa); let (vb, tb) = terms(xb); let chk = n.v(xa);
        assert!((chk - va).abs() < 1e-3 * (1.0 + chk.abs()), "term sum {va} against v {chk}");
        write!(o, "{va:.5} {vb:.5}").unwrap(); for k in 0..64 { write!(o, " {:.5}", ta[k] - tb[k]).unwrap(); } writeln!(o).unwrap(); }
}
