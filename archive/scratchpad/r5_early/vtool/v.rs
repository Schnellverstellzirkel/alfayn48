// v WEIGHTS NET FILE: the network value V of every board of FILE (u64 afterstates), one line per board: hex, table, V
use g2048::net::Net;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]);
    let p = std::fs::read(&a[3]).unwrap();
    for c in p.chunks(8) { let b = u64::from_le_bytes(c.try_into().unwrap()); println!("{:016x} {} {}", b, net.table_of(b), net.v(b)); }
}
