// envstbench FILE (speed agent, 2026-11-20): the layer starts of an --envpol file by the old loop of luck.rs and by one binary search per layer; prints whether they are equal
fn main() {
    let v = std::fs::read(std::env::args().nth(1).unwrap()).unwrap(); let n = v.len() / 9;
    let bd = |k: usize| u64::from_le_bytes(v[9 * k..9 * k + 8].try_into().unwrap()); let s0 = g2048::net::tile_sum(bd(0));
    let t = std::time::Instant::now(); let mut st: Vec<usize> = vec![0]; let mut sx = s0;
    for k in 1..n { let sy = g2048::net::tile_sum(bd(k)); while st.len() <= ((sy - s0) / 2) as usize { st.push(k); } sx = sy; } st.push(n); let t1 = t.elapsed().as_secs_f64();
    let t = std::time::Instant::now(); let lay = |k: usize| ((g2048::net::tile_sum(bd(k)) - s0) / 2) as usize; let lmax = lay(n - 1);
    let mut s2: Vec<usize> = (0..=lmax).map(|l| { let (mut a, mut b) = (0usize, n); while a < b { let m = (a + b) / 2; if lay(m) < l { a = m + 1 } else { b = m } } a }).collect(); s2.push(n);
    println!("old loop {t1:.2} s, binary search {:.4} s, {} starts, equal {}, last tile sum {sx} against {}", t.elapsed().as_secs_f64(), st.len(), st == s2, s0 + 2 * lmax as u64);
}
