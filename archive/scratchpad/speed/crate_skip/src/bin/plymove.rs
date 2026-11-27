//! plymove NET ARCH MAXPLY [CPROB] < LINES (networks agent 2026-11-23, for Tech A's record oracle set): for every input line whose
//! first token is a board (16 hex digits, cell i = nibble i, board to move), prints the board, the legal moves (LRUD order, 0/1),
//! and for each ply 1..MAXPLY the network's argmax move (0 L, 1 R, 2 U, 3 D) and the four move values (Search::scores: reward + value with ply-1
//! chance layers, as the player sees them; illegal = -1e30). Run with the table rule of the network and G2048_NETSHARE=0 for a scratch net.
use g2048::{board::*, net::{Net, W}, search::Search};
use rayon::prelude::*;
use std::io::BufRead;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::from_weights(W::load(&a[1]), &a[2]); let t = Tables::new();
    let mp: u32 = a[3].parse().unwrap(); let cprob: f32 = a.get(4).map_or(0.05, |x| x.parse().unwrap());
    let lines: Vec<String> = std::io::stdin().lock().lines().map(|l| l.unwrap()).collect();
    let out: Vec<String> = lines.par_chunks(64).flat_map(|ch| {
        Search::clear_cache(); let mut se = Search::new(&net, &t); se.cprob = cprob;
        ch.iter().filter_map(|l| { let h = l.split_whitespace().next()?; let b = u64::from_str_radix(h, 16).ok()?;
            let mut s = format!("{h} ");
            for d in 0..4 { s.push(if t.mv(b, d).0 != b { '1' } else { '0' }); }
            for p in 1..=mp { let sc = se.scores(b, p); let v: [f32; 4] = std::array::from_fn(|d| sc[d].unwrap_or(-1e30));
                let am = (0..4).max_by(|&i, &j| v[i].partial_cmp(&v[j]).unwrap()).unwrap();
                s += &format!(" | {am} {:.0} {:.0} {:.0} {:.0}", v[0], v[1], v[2], v[3]); }
            Some(s) }).collect::<Vec<_>>() }).collect();
    for s in out { println!("{s}"); }
}
