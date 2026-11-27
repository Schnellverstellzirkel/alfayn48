// envreadbench FILE (speed agent, 2026-11-20): reading an --envpol file into a Vec (as luck.rs does) against mapping it, each followed by the record check on 1 thread
use std::os::unix::io::AsRawFd;
extern "C" { fn mmap(a: *mut u8, l: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8; }
fn check(v: &[u8]) -> u64 { let n = v.len() / 9; let bd = |k: usize| u64::from_le_bytes(v[9 * k..9 * k + 8].try_into().unwrap()); let mut bad = 0u64;
    for k in 1..n { let (x, y) = (bd(k - 1), bd(k)); let (sx, sy) = (g2048::net::tile_sum(x), g2048::net::tile_sum(y)); if !(v[9 * k + 8] < 4 && (sy > sx || (sy == sx && y > x))) { bad += 1; } } bad }
fn main() { let p = std::env::args().nth(1).unwrap();
    for _ in 0..2 {
        let t = std::time::Instant::now(); let v = std::fs::read(&p).unwrap(); let t1 = t.elapsed().as_secs_f64(); let b = check(&v); let t2 = t.elapsed().as_secs_f64(); drop(v);
        let t = std::time::Instant::now(); let f = std::fs::File::open(&p).unwrap(); let len = f.metadata().unwrap().len() as usize;
        let m = unsafe { mmap(std::ptr::null_mut(), len, 1, 2 | 0x8000, f.as_raw_fd(), 0) }; let v = unsafe { std::slice::from_raw_parts(m, len) }; let t3 = t.elapsed().as_secs_f64(); let b2 = check(v); let t4 = t.elapsed().as_secs_f64();
        println!("read {t1:.2} s, read + check {t2:.2} s ({b} bad) | map (populate) {t3:.2} s, map + check {t4:.2} s ({b2} bad)");
    } }
