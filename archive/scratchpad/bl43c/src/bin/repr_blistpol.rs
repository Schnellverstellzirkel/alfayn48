//! repr_blistpol OUT FILE... (data agent 2026-11-25): live moves from architecture's G2048_BLIST=3 output ("blist GAME BOARD MOVE MASK
//! INSET SRC TABLE", MOVE 0 left 1 right 2 up 3 down as Tables::mv) to a free12 policy file for repr_freesolve6 FREE_POLICY: 10-byte
//! records (masked key u64, mask u8, source u8) sorted by key, the mask in the dump's rank naming (distinct afterstate keys of the legal
//! moves, ascending). A key seen on several boards keeps the first board's move; the count of keys whose boards disagree is printed.
use g2048::{blkt::fsym, board::Tables};
use rayon::prelude::*;
fn mask(b: u64) -> u64 { let mut m = b; for i in 0..16 { if (b >> (4 * i)) & 15 >= 11 { m |= 15 << (4 * i); } } m }
fn key(b: u64) -> u64 { let m = mask(b); (0..8).map(|s| fsym(m, s)).min().unwrap() }
fn main() {
    let a: Vec<String> = std::env::args().collect(); let t = Tables::new();
    let mut recs: Vec<(u64, u8, u8)> = Vec::new(); let (mut bad, mut nomove) = (0usize, 0usize);
    for f in &a[2..] {
        let txt = std::fs::read_to_string(f).unwrap();
        let v: Vec<Option<(u64, u8, u8)>> = txt.par_lines().filter(|l| l.starts_with("blist ")).map(|l| { let p: Vec<&str> = l.split_whitespace().collect(); if p.len() < 8 { return None; }
            let b = u64::from_str_radix(p[2], 16).ok()?; let d: usize = p[3].parse().ok()?; if d > 3 || t.mv(b, d).0 == b { return None; }
            let lg: Vec<usize> = (0..4).filter(|&e| t.mv(b, e).0 != b).collect(); let mut dk: Vec<u64> = lg.iter().map(|&e| key(t.mv(b, e).0)).collect(); dk.sort_unstable(); dk.dedup();
            let r = dk.binary_search(&key(t.mv(b, d).0)).unwrap(); let src: u8 = p.get(6).and_then(|x| x.parse().ok()).unwrap_or(255); Some((key(b), 1u8 << r, src)) }).collect();
        for x in v { match x { Some(r) => recs.push(r), None => nomove += 1 } }
    }
    recs.par_sort_by_key(|x| x.0); let mut out: Vec<(u64, u8, u8)> = Vec::with_capacity(recs.len());
    for r in recs { if let Some(l) = out.last() { if l.0 == r.0 { if l.1 != r.1 { bad += 1; } continue; } } out.push(r); }
    let bytes: Vec<u8> = out.iter().flat_map(|r| { let mut x = r.0.to_le_bytes().to_vec(); x.push(r.1); x.push(r.2); x }).collect(); std::fs::write(&a[1], bytes).unwrap();
    println!("{}: {} keys ({} lines without a legal move, {} duplicate keys with another move)", a[1], out.len(), nomove, bad);
}
