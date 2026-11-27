// repr_qflip NET PATS DUMP MODE (data agent, 2026-11-23): would 16-bit weights change the player's moves?
// On the rung 3 node dump, every spawned board below a chance node is a move decision over its legal afterstates (the
// leaves). The leaves are valued with the f32 weights, then with the weights rounded to MODE (f16 = IEEE half, bf16 =
// bfloat16, both round to nearest even), and the argmax is compared. 16-bit weights halve the card and host memory of a
// network (5.6 to 2.8 GiB for f94), which would leave room for a second network on the card.
use g2048::board::{count_empty, Tables};
use g2048::net::Net;
use std::collections::HashMap;
fn f16r(x: f32) -> f32 { // f32 -> IEEE half -> f32, round to nearest even, with subnormals
    let b = x.to_bits(); let s = b & 0x8000_0000; let a = f32::from_bits(b & 0x7fff_ffff);
    if a >= 65520.0 { return f32::from_bits(s | 0x7f80_0000); }
    let e = ((b >> 23) & 0xff) as i32 - 127; let q = if e < -14 { 2f32.powi(-24) } else { 2f32.powi(e - 10) };
    let r = (a / q).round_ties_even() * q; f32::from_bits(s | r.to_bits()) }
fn bf16r(x: f32) -> f32 { let b = x.to_bits(); let r = b.wrapping_add(0x7fff + ((b >> 16) & 1)) & 0xffff_0000; f32::from_bits(r) }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    // only the tables the dump reads (QF_TABLES, default 2,5 as repr_wlbench found), so memory is 2 GiB of weights
    let tabs: Vec<usize> = std::env::var("QF_TABLES").unwrap_or("2,5".into()).split(',').map(|x| x.parse().unwrap()).collect();
    let pats = g2048::net::patterns(&a[2]); let tl = pats.len() << (4 * pats[0].len());
    let mut net = Net::from_weights(g2048::net::W::load_tables(&a[1], tl, &tabs), &a[2]); eprintln!("tables {tabs:?}");
    let raw = std::fs::read(&a[3]).unwrap(); let d: Vec<u64> = raw.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let t = Tables::new(); let mut i = 0; let mut groups: Vec<Vec<u64>> = vec![];
    while i < d.len() { let n = d[i] as usize; i += 1; let part = &d[i..i + n]; i += n;
        for &nd in part { if count_empty(nd) == 0 { continue; } let sp = t.spawned(nd);
            for c in 0..16 { if (nd >> (4 * c)) & 0xF != 0 { continue; }
                for tile in [1u64, 2] { let (bs, _) = t.mv4(&sp, c, tile); let b = nd | tile << (4 * c);
                    let g: Vec<u64> = bs.iter().copied().filter(|&x| x != b).collect(); if g.len() >= 2 { groups.push(g); } } } } }
    for g in &groups { for &x in g { assert!(tabs.contains(&net.table_of(x)), "leaf reads table {} not loaded", net.table_of(x)); } }
    let mut v0: HashMap<u64, f32> = HashMap::new(); for g in &groups { for &x in g { v0.entry(x).or_insert_with(|| net.v(x)); } }
    // f16s: IEEE half after a power-of-two scale per table, so the largest weight fits; i16: 16-bit integers with a linear
    // scale per table (max |w| = 32767)
    let (mut over, mut sub, mut maxrel) = (0usize, 0usize, 0f64);
    let tl = net.pats.len() << net.sh;
    for &t in &tabs { let blk = &mut net.w[t * tl..(t + 1) * tl]; let mx = blk.iter().fold(0f32, |m, &x| m.max(x.abs()));
        let q = |x: f32| -> f32 { match a[4].as_str() { "f16" => f16r(x), "bf16" => bf16r(x),
            "f16s" => { let sc = 2f32.powi((mx / 32768.0).log2().ceil() as i32); f16r(x / sc) * sc }
            "i16" => { let sc = mx / 32767.0; (x / sc).round() * sc }
            _ => panic!("f16, f16s, bf16 or i16") } };
        for w in blk.iter_mut() { if *w != 0.0 { let y = q(*w); if y.is_infinite() { over += 1; } if y == 0.0 { sub += 1; } maxrel = maxrel.max(((y - *w) / *w).abs() as f64); *w = y; } }
        eprintln!("table {t}: max |weight| {mx:.3e}"); }
    let wmax = net.w.iter().fold(0f32, |m, &x| m.max(x.abs()));
    eprintln!("{}: weights overflow {over}, flushed to zero {sub}, max relative rounding {maxrel:.2e}, largest |weight| after rounding {wmax:.3e}", a[4]);
    let v1: HashMap<u64, f32> = v0.keys().map(|&x| (x, net.v(x))).collect();
    let nan = v1.values().filter(|x| !x.is_finite()).count(); if nan > 0 { eprintln!("{}: {nan} leaf values are not finite", a[4]); }
    let (mut flips, mut err, mut emax) = (0usize, 0f64, 0f64);
    let mut gaps: Vec<f64> = vec![];
    for g in &groups { let am = |m: &HashMap<u64, f32>| g.iter().enumerate().max_by(|x, y| m[x.1].total_cmp(&m[y.1])).unwrap().0;
        let (i0, i1) = (am(&v0), am(&v1)); if v0[&g[i0]] != v0[&g[i1]] { flips += 1; gaps.push((v0[&g[i0]] - v0[&g[i1]]) as f64); } }
    for (x, &y) in &v0 { let e = (v1[x] - y).abs() as f64; err += e; emax = emax.max(e); }
    gaps.sort_by(|x, y| x.total_cmp(y));
    println!("{}: {} decisions over {} distinct leaves; weights overflow {over}, flushed to zero {sub}, max relative rounding {maxrel:.2e}", a[4], groups.len(), v0.len());
    println!("  value error: mean {:.3e}, max {:.3e}; decisions changed {flips} ({:.2e}), f32 value lost by the change: median {:.3e}, max {:.3e}",
        err / v0.len() as f64, emax, flips as f64 / groups.len() as f64, gaps.get(gaps.len() / 2).copied().unwrap_or(0.0), gaps.last().copied().unwrap_or(0.0));
}
