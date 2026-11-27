//! repr_maskcurve TABLE BOARDSW DIRS (data agent 2026-11-24, round 4: errors a game of a rule against a mask table)
//! BOARDSW: (u64 real board, f64 reach weight) records, the CLOS_DUMP of repr_closurep (weight = visits per arrival).
//! DIRS: one byte per board, the rule's direction (board::Tables numbering, 255 = no rule move).
//! A board is an error when the table advises there and the rule's move is outside the mask; 255 boards are kept apart.
//! Prints the advised mass, the error mass of the rule alone, and the curve: exceptions stored heaviest first against
//! the errors a game left, for the rule (wrong only, and wrong plus no move) and for no rule at all (store every board).
//! Streams the input in chunks; memory is the sorted error weights (8 bytes each) plus the table's mapped pages.
use g2048::{blku::UMask, board::Tables};
use rayon::prelude::*;
use std::io::Read;
fn curve(name: &str, mut w: Vec<f32>, rule_bytes: f64) {
    w.par_sort_unstable_by(|a, b| b.partial_cmp(a).unwrap());
    let tot: f64 = w.iter().map(|&x| x as f64).sum(); let mut left = tot; let mut cuts = vec![1.0, 0.3, 0.1, 0.03, 0.01, 0.003, 0.001].into_iter().peekable();
    println!("{name}: {} boards, {:.4} errors a game with no exceptions", w.len(), tot);
    while let Some(&c) = cuts.peek() { if left <= c { println!("  {c} errors a game: 0 exceptions, {:.1} KB", rule_bytes / 1e3); cuts.next(); } else { break; } }
    let mut p2 = 1usize;
    for (i, &x) in w.iter().enumerate() { left -= x as f64; let k = i + 1;
        if k == p2 { println!("  {k:>10} exceptions ({:>10.1} KB): {:.5} errors a game left, last weight {:.3e}", (rule_bytes + 9.0 * k as f64) / 1e3, left.max(0.0), x); p2 *= 4; }
        while let Some(&c) = cuts.peek() { if left <= c { println!("  {c} errors a game: {k} exceptions, {:.1} KB (9 bytes each)", (rule_bytes + 9.0 * k as f64) / 1e3); cuts.next(); } else { break; } } }
    for c in cuts { println!("  {c} errors a game: not reached ({:.5} left after all {})", left.max(0.0), w.len()); }
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let um = UMask::open(&a[1]); let t = Tables::new();
    let rule_bytes: f64 = std::env::var("RULE_BYTES").ok().map_or(0.0, |v| v.parse().unwrap());
    let mut fb = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(&a[2]).unwrap());
    let mut fd = std::io::BufReader::with_capacity(1 << 22, std::fs::File::open(&a[3]).unwrap());
    let (mut all, mut cls): (Vec<f32>, Vec<u8>) = (Vec::new(), Vec::new());
    let (mut n, mut nadv, mut mass, mut madv, mut mok, mut ill) = (0u64, 0u64, 0f64, 0f64, 0f64, 0u64);
    const C: usize = 1 << 22; let mut bb = vec![0u8; 16 * C]; let mut db = vec![0u8; C];
    loop {
        let mut got = 0; while got < bb.len() { let r = fb.read(&mut bb[got..]).unwrap(); if r == 0 { break; } got += r; }
        let k = got / 16; if k == 0 { break; } fd.read_exact(&mut db[..k]).expect("one direction byte per board");
        let r: Vec<(u8, f64)> = (0..k).into_par_iter().map(|i| {
            let x = u64::from_le_bytes(bb[16 * i..16 * i + 8].try_into().unwrap()); let w = f64::from_le_bytes(bb[16 * i + 8..16 * i + 16].try_into().unwrap());
            let dd = db[i];
            // 0 = not advised, 1 = rule exact, 2 = wrong, 3 = no rule move, 4 = illegal (counted as wrong)
            match um.advise(x, |m| t.mv(x, m).0) { None => (0, w), Some(m) => { if dd > 3 { (3, w) } else if t.mv(x, dd as usize).0 == x { (4, w) } else if m[dd as usize] { (1, w) } else { (2, w) } } } }).collect();
        for &(c, w) in &r { n += 1; mass += w; if c == 0 { continue; } nadv += 1; madv += w; all.push(w as f32); cls.push(if c == 4 { 2 } else { c });
            if c == 1 { mok += w; } if c == 4 { ill += 1; } }
    }
    let pick = |f: &dyn Fn(u8) -> bool| -> Vec<f32> { all.iter().zip(cls.iter()).filter(|(_, &c)| f(c)).map(|(&w, _)| w).collect() };
    let wrong = pick(&|c| c == 2); let nnone = cls.iter().filter(|&&c| c == 3).count();
    let mw: f64 = wrong.iter().map(|&x| x as f64).sum(); let mn: f64 = all.iter().zip(cls.iter()).filter(|(_, &c)| c == 3).map(|(&w, _)| w as f64).sum();
    println!("{n} boards, mass {mass:.4} a game; advised {nadv}, mass {madv:.4}; rule exact mass {mok:.4} ({:.2}%), wrong {} boards mass {mw:.4} ({:.2}%, {ill} illegal), no move {} boards mass {mn:.4} ({:.2}%)",
        100.0 * mok / madv, wrong.len(), 100.0 * mw / madv, nnone, 100.0 * mn / madv);
    curve("rule, wrong moves only (no-move boards left to search)", wrong, rule_bytes);
    let both = pick(&|c| c >= 2); curve("rule, wrong plus no move", both, rule_bytes);
    drop(cls); curve("no rule (every advised board stored)", all, 0.0);
}
