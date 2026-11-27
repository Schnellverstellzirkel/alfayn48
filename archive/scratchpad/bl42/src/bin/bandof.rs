//! bandof STAGES BOARD(hex)...: the band and the table each board reads under the table rule of the environment
//! (G2048_SUMSPLIT, G2048_TIGHT, G2048_TMAP, G2048_CHAINBAND). No weights are needed: the tables are zero pages.
use g2048::net::Net;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let stages: usize = a[1].parse().unwrap();
    let n = Net::from_weights(vec![0f32; stages * (8 << 24)], "8x6");
    for x in &a[2..] { let b = u64::from_str_radix(x, 16).unwrap(); println!("{x} band {} table {}", n.band(b), n.table_of(b)); }
}
