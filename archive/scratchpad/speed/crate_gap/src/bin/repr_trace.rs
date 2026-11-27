//! repr_trace (data agent): the lossless coded forms of luck's trace files (src/repr_trace.rs).
//!   repr_trace enc RAW OUT [LEVEL]   OUT = G2048RT2 (zstd LEVEL, default 19) or, with LEVEL 0, G2048RT1; written only if
//!                                    read_any(OUT) equals the raw words, and checked again after the write
//!   repr_trace dec IN OUT            the raw words back
//!   repr_trace check RAW IN          read_any(IN) against the raw words, word for word
use g2048::board::Tables;
use g2048::repr_trace;
fn raw(p: &str) -> Vec<u64> { std::fs::read(p).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new(); let t0 = std::time::Instant::now();
    match a[1].as_str() {
        "enc" => { let lv: i32 = a.get(4).map_or(19, |x| x.parse().unwrap()); let r = raw(&a[2]); let z1 = repr_trace::encode(&t, &r);
            assert!(repr_trace::decode(&t, &z1) == r, "decode differs from the raw trace");
            let z = if lv > 0 { repr_trace::wrap(&z1, lv) } else { z1.clone() }; let tmp = format!("{}.tmp", a[3]); std::fs::write(&tmp, &z).unwrap();
            assert!(repr_trace::read_any(&tmp) == r, "the written file does not read back"); std::fs::rename(&tmp, &a[3]).unwrap();
            let esc = z1.iter().filter(|&&c| c == 0xFE).count();
            println!("repr_trace enc {}: {} words, {} bytes raw, {} bytes coded ({:.1} times), {} escape bytes at most, read back equal, {:.2} s",
                a[2], r.len(), 8 * r.len(), z.len(), 8.0 * r.len() as f64 / z.len() as f64, esc, t0.elapsed().as_secs_f64()); }
        "dec" => { let r = repr_trace::read_any(&a[2]); std::fs::write(&a[3], r.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); println!("repr_trace dec: {} words, {:.2} s", r.len(), t0.elapsed().as_secs_f64()); }
        "check" => { let r = raw(&a[2]); let d = repr_trace::read_any(&a[3]); let t1 = t0.elapsed().as_secs_f64(); assert!(d == r, "DIFFERENT"); println!("repr_trace check {}: {} words equal (read {:.2} s)", a[3], r.len(), t1); }
        _ => panic!("modes: enc, dec, check"),
    }
}
