//! reachsurv (Lean agent, 2026-11-24): for a board to move, per legal move, the exact probability of reaching a target board
//! within the next n new tiles, with play that maximizes that probability (a board with no legal move is 0). A target reached
//! once counts as 1 even if the game dies later. Target "literal": the 16384 at r0c0 and r0c3 at least 2048. Target "general":
//! the 16384 in a corner and the far end of that corner's row or column at least 2048.
//! Usage: reachsurv BOARD_HEX[,BOARD_HEX...] N1,N2,...   (cell i at nibble i, as in the traces)
use g2048::board::*;
use std::collections::HashMap;

fn tgt(a: Board, gen: bool) -> bool {
    let e = |i: usize| ((a >> (4 * i)) & 15) as u32;
    if !gen { return e(0) == 14 && e(3) >= 11; }
    [(0, 3, 12), (3, 0, 15), (12, 15, 0), (15, 12, 3)].iter().any(|&(c, f1, f2)| e(c) == 14 && (e(f1) >= 11 || e(f2) >= 11))
}

fn r(t: &Tables, a: Board, n: u32, gen: bool, memo: &mut HashMap<(u64, u32), f32>) -> f32 {
    if tgt(a, gen) { return 1.0; }
    if n == 0 { return 0.0; }
    if let Some(&v) = memo.get(&(a, n)) { return v; }
    let (mut sum, mut ne) = (0f32, 0u32);
    for i in 0..16 {
        if (a >> (4 * i)) & 15 != 0 { continue; }
        ne += 1;
        for (tile, w) in [(1u64, 0.9f32), (2u64, 0.1f32)] {
            let b = a | tile << (4 * i); let mut best = 0f32;
            for d in 0..4 { let (x, _) = t.mv(b, d); if x == b { continue; } let v = r(t, x, n - 1, gen, memo); if v > best { best = v; if best >= 1.0 { break; } } }
            sum += w * best;
        }
    }
    let v = if ne == 0 { 0.0 } else { sum / ne as f32 };
    memo.insert((a, n), v);
    v
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ns: Vec<u32> = a[2].split(',').map(|x| x.parse().unwrap()).collect();
    let t = Tables::new();
    for bs in a[1].split(',') {
        let b = u64::from_str_radix(bs, 16).unwrap();
        for gen in [false, true] {
            for &n in &ns {
                let mut memo = HashMap::new(); let mut row = String::new();
                for d in 0..4 { let (x, _) = t.mv(b, d); if x == b { row += " -"; continue; } row += &format!(" {:.6}", r(&t, x, n, gen, &mut memo)); }
                println!("{bs} target {} n {n}: L R U D{row} ({} boards cached)", if gen { "general" } else { "literal" }, memo.len());
            }
        }
    }
}
