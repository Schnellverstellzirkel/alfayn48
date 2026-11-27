//! repr_ovlcopy NET (data agent): load NET the way the player does (W::load, with G2048_NETOVL set) and compare the
//! checksum of the weights it gets with the derived checksum written in the overlay at diff time.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t0 = std::time::Instant::now();
    let w = g2048::net::W::load(&a[1]);
    let s = g2048::net::w_checksum(g2048::repr_netovl::bytes_of(&w));
    let o = std::env::var("G2048_NETOVL").ok().map(|p| g2048::repr_netovl::Ovl::head(&p).unwrap());
    let want = o.as_ref().map_or(0, |o| o.full_sum);
    println!("{}: shared {}, weights sum {s:016x}, overlay's derived sum {want:016x}: {} ({:.1} s)", a[1], w.is_shared(), if s == want { "SAME" } else { "DIFFERENT" }, t0.elapsed().as_secs_f64());
    if s != want { std::process::exit(1); }
}
