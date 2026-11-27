//! repr_zhot (data agent, 2026-11-21): how often real games hit each layer of the masked tables, and what each layer
//! weighs on disk, to choose a form per layer (old, block, decoded in RAM).
//!   repr_zhot TRACE[,TRACE..] MAXBOARDS [--rel DIR] DIR...   (the --umask tables in the order of player.conf)
//! The lookups are those of repr_zprobe (the player's order: the first table with a mask stops, then the relabelled
//! table). Per layer: lookups, lookups with a mask, the bytes of its files, the form it is in (zk = block form).
use g2048::blkl::ZLayer;
use g2048::blku::{rel3, tile_sum, UMask};
use std::collections::HashMap;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let maxb: usize = a[2].parse().unwrap();
    let mut dirs: Vec<String> = Vec::new(); let mut rel: Option<String> = None; let mut i = 3;
    while i < a.len() { if a[i] == "--rel" { rel = Some(a[i + 1].clone()); i += 2; } else { dirs.push(a[i].clone()); i += 1; } }
    let mut all = dirs.clone(); if let Some(r) = &rel { all.push(r.clone()); }
    let ums: Vec<UMask> = all.iter().map(|d| UMask::open(d)).collect();
    let mut boards = Vec::new();
    for tr in a[1].split(',') { let mut k = 0usize; for &w in &g2048::repr_trace::read_any(tr) { if w == 0 { k = 0; continue; } if k % 2 == 0 { boards.push(w); } k += 1; } }
    boards.truncate(maxb); let games = boards.len();
    let mut lref: HashMap<(usize, usize, usize), Option<ZLayer>> = HashMap::new(); let mut cnt: HashMap<(usize, usize, usize), (u64, u64)> = HashMap::new();
    let nrel = rel.is_some() as usize; let nu = ums.len() - nrel; let t0 = std::time::Instant::now();
    for &b in &boards {
        let mut ask = |ti: usize, bb: u64| -> bool {
            let um = &ums[ti]; let Some((_, f, h, j, c, _)) = um.t.locate(bb) else { return false };
            let z = lref.entry((ti, f, h)).or_insert_with(|| ZLayer::open(&format!("{}/F{f}", all[ti]), h)); let Some(z) = z.as_ref() else { return false };
            let fam = &um.t.fams[f]; let idx = fam.x.rank(h, c) * fam.nl + j; let m = z.read(idx) != 0;
            let e = cnt.entry((ti, f, h)).or_insert((0, 0)); e.0 += 1; e.1 += m as u64; m };
        let mut done = false;
        for ti in 0..nu { if ask(ti, b) { done = true; break; } }
        if !done && nrel == 1 && tile_sum(b) >= 16384 && (0..16).any(|q| (b >> (4 * q)) & 15 >= 14) { if let Some(b3) = rel3(b) { ask(nu, b3); } }
    }
    eprintln!("repr_zhot: {} boards, {:.0} s", games, t0.elapsed().as_secs_f64());
    let size = |ti: usize, f: usize, h: usize| -> (u64, bool) { let d = format!("{}/F{f}", all[ti]); let mut s = 0u64; let mut zk = false;
        if let Ok(rd) = std::fs::read_dir(&d) { for e in rd.flatten() { let n = e.file_name().into_string().unwrap(); if let Some(r) = n.strip_prefix(&format!("L{h}.")) { if !r.contains('.') { s += e.metadata().unwrap().len(); if r == "zk" { zk = true; } } } } } (s, zk) };
    for ti in 0..all.len() {
        let mut v: Vec<((usize, usize), u64, u64, u64, bool)> = cnt.iter().filter(|(k, _)| k.0 == ti).map(|(k, c)| { let (s, zk) = size(ti, k.1, k.2); ((k.1, k.2), c.0, c.1, s, zk) }).collect();
        v.sort_by(|x, y| y.1.cmp(&x.1)); let tot: u64 = v.iter().map(|x| x.1).sum(); let tb: u64 = v.iter().map(|x| x.3).sum();
        println!("table {} : {} lookups ({:.3} per board), {} layers touched, {:.2} GB in them", all[ti], tot, tot as f64 / games as f64, v.len(), tb as f64 / 1e9);
        let lb: u64 = v.iter().filter(|x| x.4).map(|x| x.1).sum(); println!("  {} lookups ({:.1}%) in block-form layers, {} in old-form layers", lb, 100.0 * lb as f64 / tot.max(1) as f64, tot - lb);
        let (mut cl, mut cb) = (0u64, 0u64);
        for (q, x) in v.iter().enumerate() { cl += x.1; cb += x.3;
            if q < 12 || [0.5, 0.8, 0.9, 0.95, 0.99].iter().any(|&p| (cl as f64) >= p * tot as f64 && ((cl - x.1) as f64) < p * tot as f64) {
                println!("  F{} L{}: {} lookups ({} with a mask), {:.1} MB {} | cumulative {:.1}% of lookups in {:.2} GB", x.0 .0, x.0 .1, x.1, x.2, x.3 as f64 / 1e6, if x.4 { "block" } else { "old" }, 100.0 * cl as f64 / tot as f64, cb as f64 / 1e9); } }
    }
}
