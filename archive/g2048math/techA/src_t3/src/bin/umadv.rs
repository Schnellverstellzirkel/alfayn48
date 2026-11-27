//! umadv (tech A 2026-11-26): the masks of the live masked tables on given boards, asked in the player's order.
//!   umadv DIR[,DIR...] BOARDS.txt        BOARDS.txt: one hex board per line (anything after the board is kept)
//! Prints "BOARD REST | first advising table index, its mask as LRUD letters, then each table's own mask (- = no advice)".
use g2048::{blku::UMask, board::Tables};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    let dirs: Vec<&str> = a[1].split(',').collect(); let ums: Vec<UMask> = dirs.iter().map(|d| UMask::open(d)).collect();
    let ml = |m: [bool; 4]| -> String { (0..4).filter(|&d| m[d]).map(|d| ['L', 'R', 'U', 'D'][d]).collect() };
    for l in std::fs::read_to_string(&a[2]).unwrap().lines() {
        let mut it = l.splitn(2, ' '); let hx = it.next().unwrap(); let rest = it.next().unwrap_or("");
        let b = u64::from_str_radix(hx, 16).unwrap();
        let ms: Vec<Option<[bool; 4]>> = ums.iter().map(|u| u.advise(b, |d| t.mv(b, d).0)).collect();
        let first = ms.iter().position(|m| m.is_some());
        println!("{hx} {rest} | {} {} | {}", first.map_or("none".to_string(), |i| i.to_string()), first.map_or("-".to_string(), |i| ml(ms[i].unwrap())),
            ms.iter().map(|m| m.map_or("-".to_string(), |x| ml(x))).collect::<Vec<_>>().join(" "));
    }
}
