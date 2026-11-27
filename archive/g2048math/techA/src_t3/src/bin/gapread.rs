//! gapread DIR (techniques agent A, 2026-11-24): reads DIR/probe.txt (blku --probe on the gap images: image hex, value, four move values
//! on the turned image, turn), DIR/orig.bin, DIR/img.bin, DIR/played.bin (gapfam). For every original whose image the table holds: is our
//! played move the image's best (within 2e-4), and the value it loses on the image, by gap level and tile-sum band. The shift keeps the cells,
//! so a direction on the original is the same direction on the image. Writes DIR/dis.txt: original, played afterstate, image-best afterstate,
//! loss, for the disagreements.
use g2048::{board::*, blkt::fsym}; use std::{collections::HashMap, io::Write};
fn rd(f: &str) -> Vec<u64> { std::fs::read(f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let d = &a[1]; let t = Tables::new();
    let mut pr: HashMap<u64, (f32, [f32; 4], usize)> = HashMap::new();
    let pn = a.get(2).cloned().unwrap_or("probe".into()); for l in std::fs::read_to_string(format!("{d}/{pn}.txt")).unwrap().lines() { let f: Vec<&str> = l.split_whitespace().collect();
        let m: Vec<f32> = f[2..6].iter().map(|x| x.parse().unwrap()).collect(); pr.insert(u64::from_str_radix(f[0], 16).unwrap(), (f[1].parse().unwrap(), [m[0], m[1], m[2], m[3]], f[6].parse().unwrap())); }
    let (o, y, x) = (rd(&format!("{d}/orig.bin")), rd(&format!("{d}/img.bin")), rd(&format!("{d}/played.bin")));
    let mut out = std::io::BufWriter::new(std::fs::File::create(format!("{d}/dis{}.txt", if pn == "probe" { String::new() } else { format!("_{pn}") })).unwrap());
    // vals_PROBENAME.bin (2026-11-24 22:55, failure study): per original line two f32, the image value of the played move and of the best
    // move (NaN, NaN when the line is not read), so the loss can be summed per game.
    let mut vo = std::io::BufWriter::new(std::fs::File::create(format!("{d}/vals_{pn}.bin")).unwrap()); let mut vrow = vec![(f32::NAN, f32::NAN); o.len()];
    let bands = [16384u64, 20480, 22528, 24576, 26624, 28672]; let mut st = vec![[0f64; 6]; 2 * (bands.len() - 1)]; let mut hist = [0u64; 8]; let (mut n, mut nf) = (0u64, 0u64);
    for i in 0..o.len() { let (b, im, px) = (o[i], y[i], x[i]); let Some(&(_v, m, tn)) = pr.get(&im) else { continue }; nf += 1;
        let Some(dp) = (0..4).find(|&dd| { let z = t.mv(b, dd).0; z != b && z == px }) else { continue };
        let val = |dd: usize| -> Option<f32> { let z = t.mv(im, dd).0; if z == im { return None; } let tz = fsym(z, tn); let ti = fsym(im, tn); (0..4).find(|&e| { let w = t.mv(ti, e).0; w != ti && w == tz }).map(|e| m[e]) };
        let vs: Vec<(usize, f32)> = (0..4).filter_map(|dd| val(dd).map(|v| (dd, v))).collect(); let Some(vp) = val(dp) else { continue }; if m.iter().all(|&q| q < 0.0) { continue; }
        let &(db, vb) = vs.iter().max_by(|p, q| p.1.partial_cmp(&q.1).unwrap()).unwrap(); let loss = vb - vp; n += 1; vrow[i] = (vp, vb);
        let mut lv = 0u32; let mut top = 0u64; for c in 0..16 { let v = (b >> (4 * c)) & 15; if v > 0 { lv |= 1 << v; top = top.max(v); } } let h = (1..top).rev().find(|&g| lv >> g & 1 == 0).unwrap();
        let s = g2048::blku::tile_sum(b); let k = bands.windows(2).position(|w| s >= w[0] && s < w[1]).unwrap_or(0) + if h == 12 { bands.len() - 1 } else { 0 };
        st[k][0] += 1.0; if loss <= 2e-4 { st[k][1] += 1.0; } if db == dp { st[k][2] += 1.0; } st[k][3] += loss as f64; st[k][4] += vb as f64;
        let q = if loss <= 2e-4 { 0 } else if loss < 1e-3 { 1 } else if loss < 3e-3 { 2 } else if loss < 1e-2 { 3 } else if loss < 3e-2 { 4 } else if loss < 0.1 { 5 } else { 6 }; hist[q] += 1;
        if loss > 2e-4 { writeln!(out, "{:016x} {:016x} {:016x} {:.6} {}", b, px, t.mv(b, db).0, loss, h).unwrap(); } }
    for &(p, q) in &vrow { vo.write_all(&p.to_le_bytes()).unwrap(); vo.write_all(&q.to_le_bytes()).unwrap(); }
    println!("gapread: {} originals, {} with the image in the table, {} read", o.len(), nf, n);
    for k in 0..st.len() { let c = st[k]; if c[0] == 0.0 { continue; } let bi = k % (bands.len() - 1);
        println!("  h {} tile sum {} to {}: {} boards, our move within 2e-4 of the image's best {:.2}%, the same move {:.2}%, mean loss {:.5}, mean image value {:.4}", if k >= bands.len() - 1 { 12 } else { 13 }, bands[bi], bands[bi + 1] - 1, c[0], 100.0 * c[1] / c[0], 100.0 * c[2] / c[0], c[3] / c[0], c[4] / c[0]); }
    println!("  loss bins (<=2e-4, 1e-3, 3e-3, 1e-2, 3e-2, 0.1, more): {}", hist.iter().take(7).map(|v| format!("{:.2}%", 100.0 * *v as f64 / n.max(1) as f64)).collect::<Vec<_>>().join(" "));
}
