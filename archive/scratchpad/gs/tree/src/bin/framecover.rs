//! framecover TRACE LO HI SPEC...: for the games of a trace that die with a tile sum in [LO, HI), the share of the
//! boards k moves before the death that lie in one of the frames (specs in the order given), and the classes of the
//! boards outside every frame (tiles of 128 and above with their cells, board turned to its largest reading).
//! Also the share of all boards of the range that lie in a frame (1 board in 20).
use g2048::tb::Tb;
use std::collections::HashMap;
fn tsum(b: u64) -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e > 0 { 1u64 << e } else { 0 } }).sum() }
fn sym(b: u64, t: usize) -> u64 {
    let mut o = 0u64;
    for i in 0..16 { let (mut y, mut x) = (i / 4, i % 4); if t & 4 != 0 { std::mem::swap(&mut y, &mut x); } for _ in 0..(t & 3) { let ny = x; let nx = 3 - y; y = ny; x = nx; }
        o |= ((b >> (4 * i)) & 15) << (4 * (4 * y + x)); }
    o
}
fn class(b: u64, g: u64) -> u64 {
    let mut m = 0u64; for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= g { m |= e << (4 * i); } }
    (0..8).map(|t| sym(m, t)).max().unwrap()
}
fn show(c: u64) -> String { (0..4).map(|r| (0..4).map(|q| { let e = (c >> (4 * (4 * (3 - r) + (3 - q)))) & 15; if e == 0 { " .".to_string() } else { format!("{:2}", e) } }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" / ") }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let raw = std::fs::read(&a[1]).unwrap(); let lo: u64 = a[2].parse().unwrap(); let hi: u64 = a[3].parse().unwrap();
    let tbs: Vec<Tb> = a[4..].iter().map(|s| Tb::load(s, usize::MAX)).collect();
    let w: Vec<u64> = raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let inframe = |b: u64| tbs.iter().position(|t| t.norm(b).is_some());
    let ks = [0usize, 1, 2, 4, 8, 12, 16, 24, 32, 48, 64, 96, 128, 200];
    let mut inn = vec![0u32; ks.len()]; let mut cnt = vec![0u32; ks.len()];
    let mut out: HashMap<u64, u32> = HashMap::new(); let mut nout = 0u32; let mut fr: HashMap<usize, u32> = HashMap::new();
    let (mut all, mut allin) = (0u64, 0u64); let (mut st, mut deaths, mut games) = (0usize, 0u32, 0u32);
    let (mut dall, mut dout) = (0u32, 0u32);
    for i in 0..w.len() {
        if w[i] != 0 { continue; }
        let g = &w[st..i]; st = i + 1; if g.is_empty() { continue; }
        games += 1;
        for (j, &b) in g.iter().enumerate() { if j % 20 == 0 { let s = tsum(b); if s >= lo && s < hi { all += 1; if inframe(b).is_some() { allin += 1; } } } }
        let last = *g.last().unwrap(); let s = tsum(last);
        if (0..16).any(|j| (last >> (4 * j)) & 15 == 15) || s < lo || s >= hi { continue; }
        deaths += 1;
        for (ki, &k) in ks.iter().enumerate() { if g.len() > k { cnt[ki] += 1; if inframe(g[g.len() - 1 - k]).is_some() { inn[ki] += 1; } } }
        // the last 40 boards: outside every frame for most of them?
        let lastn = &g[g.len().saturating_sub(40)..]; let o = lastn.iter().filter(|&&b| inframe(b).is_none()).count();
        dall += 1; if 2 * o > lastn.len() { dout += 1; }
        for &b in lastn { match inframe(b) { Some(f) => *fr.entry(f).or_insert(0) += 1, None => { *out.entry(class(b, 7)).or_insert(0) += 1; nout += 1; } } }
    }
    println!("{games} games, {deaths} die with a last tile sum in [{lo}, {hi}); of the boards of that range (1 in 20), {:.1}% lie in a frame", 100.0 * allin as f64 / all.max(1) as f64);
    println!("moves before the death: share of the boards in a frame");
    for (ki, &k) in ks.iter().enumerate() { println!("  {:3}: {:5.1}%  ({} boards)", k, 100.0 * inn[ki] as f64 / cnt[ki].max(1) as f64, cnt[ki]); }
    println!("deaths whose last 40 boards are mostly outside every frame: {} of {} ({:.1}%)", dout, dall, 100.0 * dout as f64 / dall.max(1) as f64);
    let mut v: Vec<(u64, u32)> = out.into_iter().collect(); v.sort_by(|x, y| y.1.cmp(&x.1));
    println!("classes of the boards outside every frame in the last 40 moves ({} boards, {} classes):", nout, v.len());
    let mut acc = 0u32; for (j, (c, n)) in v.iter().enumerate() { acc += n; if j < 25 { println!("  {:5.1}% (cum {:5.1}%)  {}", 100.0 * *n as f64 / nout as f64, 100.0 * acc as f64 / nout as f64, show(*c)); } }
    let mut f: Vec<(usize, u32)> = fr.into_iter().collect(); f.sort_by(|x, y| y.1.cmp(&x.1));
    println!("frames holding the boards of the last 40 moves:");
    for (i, n) in f.iter().take(15) { println!("  {:6} boards  {}", n, a[4 + i]); }
}
