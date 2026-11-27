//! arrval NET ARR OUTV (architecture agent, 2026-11-22): V of each board of ARR (u64 afterstates, 0 = none) under NET (8x6), written
//! to OUTV as f32 (NaN for 0), for N/arrive.py
use g2048::net::Net;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], "8x6");
    let pb = std::fs::read(&a[2]).unwrap();
    let v: Vec<u8> = pb.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap()))
        .map(|b| if b == 0 { f32::NAN } else { net.v(b) }).flat_map(|x| x.to_le_bytes()).collect();
    std::fs::write(&a[3], v).unwrap();
}
