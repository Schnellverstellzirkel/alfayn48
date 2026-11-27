//! tbvalue SPEC VALUES LO HI [--pool FILE | BOARD(hex)...]: the exact value, read in a value file of a frame
//! (`tb solve --values`), of boards to move. LO and HI are the first and last layers (half-sums) the file holds
//! (a file written with G2048_VMIN or G2048_VRANGES has holes outside its ranges: a board there is refused).
//! With a pool: count, mean and quantiles of the boards that lie in the frame and in the stored layers.
use g2048::tb::Tb;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let tb = Tb::load(&a[1], usize::MAX); let f = std::fs::File::open(&a[2]).unwrap(); let flen = f.metadata().unwrap().len();
    let (lo, hi): (usize, usize) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let value = |b: u64| -> Result<f32, String> {
        let Some((p, b2, _)) = tb.norm(b) else { return Err("outside the frame".into()) };
        let (_, h) = tb.digits(p, b2);
        if h < lo || h > hi { return Err(format!("layer {h} is not in the file")); }
        tb.state_value(&f, flen, p, b2).ok_or("beyond the file".into())
    };
    if a.get(5).map_or(false, |x| x == "--pool") {
        let pool: Vec<u64> = std::fs::read(&a[6]).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let (mut v, mut out, mut lay) = (Vec::new(), 0, 0);
        for &b in &pool { match value(b) { Ok(x) => v.push(x), Err(e) => if e.starts_with("outside") { out += 1 } else { lay += 1 } } }
        v.sort_by(|x, y| x.partial_cmp(y).unwrap());
        if v.is_empty() { println!("{} boards: none valued ({} outside the frame, {} outside the stored layers)", pool.len(), out, lay); return; }
        let q = |f: f64| v[((v.len() - 1) as f64 * f) as usize]; let mean = v.iter().map(|&x| x as f64).sum::<f64>() / v.len() as f64;
        println!("{} boards, {} valued ({} outside the frame, {} outside the stored layers) | mean {:.5} | 5% {:.4} 25% {:.4} median {:.4} 75% {:.4} 95% {:.4}", pool.len(), v.len(), out, lay, mean, q(0.05), q(0.25), q(0.5), q(0.75), q(0.95));
    } else {
        for x in &a[5..] { let b = u64::from_str_radix(x, 16).unwrap(); match value(b) { Ok(v) => println!("{x} {v:.6}"), Err(e) => println!("{x} {e}") } }
    }
}
