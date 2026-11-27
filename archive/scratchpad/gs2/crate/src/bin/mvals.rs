//! mvals WEIGHTS NET PLY HEX...: for each board (u64 in hex, four bits per cell), the search score of every move
//! at PLY plies (reward + value, as the player ranks them), the afterstate, and the 1-ply score.
use g2048::{board::*, net::Net, search::Search};
fn show(b: u64) -> String { (0..4).map(|r| (0..4).map(|c| { let e = (b >> (4 * (4 * r + c))) & 0xF; if e == 0 { " .".to_string() } else { format!("{:2}", e) } }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" / ") }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1], &a[2]); let t = Tables::new(); let ply: u32 = a[3].parse().unwrap();
    let s = Search::new(&net, &t);
    for h in &a[4..] { let b = u64::from_str_radix(h, 16).unwrap();
        println!("board {}", show(b));
        let (sp, s1) = (s.scores(b, ply), s.scores(b, 1));
        for d in 0..4 { if let Some(v) = sp[d] { let (aft, r) = t.mv(b, d); println!("  move {d}: {ply}-ply {:12.1}  1-ply {:12.1}  reward {:6}  after {}", v, s1[d].unwrap(), r, show(aft)); } } }
}
