//! repr_wzero NET (data agent): how much of a weight file holds its table's most common value (the initial value), per table, at the level of a weight, a 64 B
//! line (16 weights), a 4 KB page, a 64 KB block and a 2 MB region. The bound on a lossless sparse form on the card.
use g2048::repr_netovl::{map_f32, BLK};
use rayon::prelude::*;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let w = map_f32(&a[1]);
    let tl = 8 * BLK; let nt = w.len() / tl;
    let lv = [1usize, 16, 1024, 16384, 1 << 19];
    println!("table | zero weights | zero 64 B lines | zero 4 KB pages | zero 64 KB | zero 2 MB");
    let mut tot = vec![0usize; lv.len()];
    for t in 0..nt {
        let s = &w[t * tl..(t + 1) * tl];
        // the most common value of the table (the initial value of slots never trained), from every 97th weight
        let mut h = std::collections::HashMap::new(); for x in s.iter().step_by(97) { *h.entry(x.to_bits()).or_insert(0usize) += 1; }
        let (m, mn) = h.into_iter().max_by_key(|x| x.1).unwrap();
        let z: Vec<usize> = lv.iter().map(|&g| s.par_chunks(g).filter(|c| c.iter().all(|x| x.to_bits() == m)).count() * g).collect();
        print!("[mode {} in {:.1}% of the sample] ", f32::from_bits(m), 100.0 * mn as f64 * 97.0 / tl as f64);
        for k in 0..lv.len() { tot[k] += z[k]; }
        println!("{t} | {} |", z.iter().map(|&x| format!("{:.1}%", 100.0 * x as f64 / tl as f64)).collect::<Vec<_>>().join(" | "));
    }
    println!("all | {} |", tot.iter().map(|&x| format!("{:.1}%", 100.0 * x as f64 / w.len() as f64)).collect::<Vec<_>>().join(" | "));
}
