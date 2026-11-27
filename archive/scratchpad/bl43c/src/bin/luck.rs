//! luck WEIGHTS NET GAMES SEED PLY [--pool FILE] [--out FILE]: games with a PLY-ply search to the death or to the
//! 32768, with the luck of every spawn written down, for an estimate of the 32768 rate with less variance than the
//! plain count of wins (MATH.md, Lemma 117; runs/luckfit.py does the estimate).
//! After the player's move to the afterstate x, the search has valued every board x + spawn with PLY - 1 plies: u.
//! The luck of the spawn is u(the board that came) - E[u], and E[u] is the search value of x, so it costs one cached
//! lookup. Its mean is zero whatever the player and whatever u, so any fixed weighted sum of the lucks of a game can
//! be subtracted from its outcome without bias. PLY = 1 pays one more chance layer per move for E[u].
//! One line per game on --out: won, reached 16384, moves, score, then per band of 1024 of the tile sum of x
//! (33 bands, the last is 32768 and more): the sum of the lucks, and the sum of the relative lucks u / E[u] - 1.
//! The last number of the line is the tile sum of the last board of the game (the board of the death, of the
//! 32768, or of the arrival with --dump). The tile sum never goes down, so it tells which levels the game reached.
//! --pool FILE: game g starts from board g of FILE (u64 boards), as in bandsearch.
//! PLY can be a list by tile sum of the board, as in bandsearch: "3,24576:5" plays 3-ply below a tile sum of 24576 and
//! 5-ply from there. The luck of a move uses the ply of that move.
//! --dump SUM FILE: a game stops at its first board with a tile sum of SUM or more, and these arrival boards are
//! written to FILE (u64 boards, in the order of the games) as a pool for runs on the last part of the road.
//! --cprob P: the search looks only one ply further below a branch of probability under P (0 = off).
//! --sq TABLE TOP: a strict squeeze table in score mode (sqtable TOP score ...). Every afterstate inside the table takes
//! its exact table value in the search (as arm C of sqsearch).
//! --spol TOP:WA:WB:POLICY (several can be given): a score-mode table of the sliding squeeze (src/bin/sq3s.rs) for the
//! frame with the top row TOP (four hex digits, left to right) and the walls 2^WA and 2^WB. On every board of that
//! frame the stored move is played. The lucks still use the search values of the network: any function of the
//! board gives lucks of mean zero, whoever picks the moves.
//! --dg SUM: on a board with a tile sum of SUM or more that no frame holds, the search runs on the board with its highest
//! gap closed (net::gapdown, MATH.md Lemma 129) and its move is played on the real board: the policy of the first stage
//! plays the later stages. The lucks use the search values of the real boards.
//! --rollout R:K:Z:WB[:all]: rollouts on overdue boards (net::overdue), or on every board with `all`. Each legal move
//! is played R times: a spawn, then up to K moves (0 = to the end of the game) by the fast player (the frames, a
//! 1-ply search elsewhere), with the same spawn seeds for every move. The return of a rollout is the points won, plus
//! the 1-ply value of the last board when the game is still alive, plus WB when the 32768 was made. The move of the
//! normal player is kept unless another move has a mean return above it by more than Z standard errors of the
//! paired difference.
//! --plyempty E:N,E:N,...: a board with E empty cells is searched N plies deep (nearly full boards have few spawns,
//! so a deep search is cheap there). Boards with another count keep the ply of PLY.
//! --plyover N: on an overdue board (net::overdue) the search is N plies deep. --overskip (with --plyover): on such a
//! board no frame is asked, the deep search decides.
//! --dgjam (with --dg): only on overdue boards (net::overdue: the tile sum has passed a crossing and its tile is not made).
//! --dgover (with --dg): a board with its gap closed is chosen before a frame.
//! --lazy (with --pool): only the tables that a game from these boards can read are loaded (the tables of the band
//! of the smallest tile sum of the pool and of the later bands). The results are the same and the memory is less.
//! --envpol FILE: the policy of an exact solve inside an envelope (src/bin/envsolve.rs, MATH.md Proposition 135): records
//! of 9 bytes (board u64, move u8), sorted by tile sum, then by board. On a board of the file the stored move is played,
//! before every frame and before the search. Elsewhere the play is as without the option. A last line counts the
//! moves from the table, the other moves, and the games where a board to move was not in the table.
use g2048::{board::*, net::Net, relax::{to_blocks, Geo}, search::Search, sq::Sq, sqpol::{SlidePol, frame}, tb::Tb};
use rayon::prelude::*;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
const NB: usize = 33;
// --aftershock helper (techniques agent A 2026-11-24): adjacent equal pairs of nonzero tiles (the merges on the board)
fn pairs_of(b: u64) -> u32 { let c = |i: usize| (b >> (4 * i)) & 15; let mut n = 0; for r in 0..4 { for k in 0..4 { let i = r * 4 + k; if c(i) == 0 { continue; }
    if k < 3 && c(i) == c(i + 1) { n += 1; } if r < 3 && c(i) == c(i + 4) { n += 1; } } } n }
fn tsum(x: u64) -> u64 { (0..16).map(|i| (x >> (4 * i)) & 0xF).filter(|&k| k > 0).map(|k| 1u64 << k).sum() }
/// the tiles 2^g and above are the full chain 2^g .. 2^14, each once (g = 0: no condition)
fn chain_ok(b: u64, g: u64) -> bool { g == 0 || blocks_ok(b, g, 15 - g) }
/// the tiles 2^g and above are k pairwise distinct tiles (the boards of the blocks game of level g, src/relax.rs)
fn blocks_ok(b: u64, g: u64, k: u64) -> bool {
    let (mut seen, mut n) = (0u32, 0u64);
    for i in 0..16 { let e = (b >> (4 * i)) & 15; if e >= g { if seen >> e & 1 != 0 { return false; } seen |= 1 << e; n += 1; } }
    n == k
}

/// value of the afterstate `a` along its best merging line of up to `n` more moves: the new tile is averaged, then the player
/// either stops (the ordinary value of the board, `leafd` chance layers deep) or plays a move that merges something and goes on.
fn cline(s: &Search, t: &Tables, a: u64, n: usize, ply: u32, leafd: u32, deeper: u32) -> f32 {
    if n == 0 { return s.after_v(a, ply, leafd + 1); }   // the end of the line: one chance node of the search (batched leaves, cached)
    let (mut sum, mut ne) = (0f32, 0u32);
    for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; } ne += 1;
        for (e, w) in [(1u64, 0.9f32), (2u64, 0.1f32)] { let y = a | e << (4 * i);
            let mut v = s.state_v(y, ply, leafd).unwrap_or(0.0);
            if n > 0 { for d in 0..4 { let (z, r) = t.mv(y, d); if z == y || r == 0 { continue; } let c = r as f32 + cline(s, t, z, n - 1, ply, deeper, deeper); if c > v { v = c; } } }
            sum += w * v; } }
    if ne == 0 { 0.0 } else { sum / ne as f32 } }
/// value of the afterstate `a` along the fixed line `rest` (directions): the new tile is averaged, then the player either stops
/// (the ordinary value of the board, `leafd` chance layers deep) or plays the next move of the line when it is legal and goes on.
fn pline(s: &Search, t: &Tables, a: u64, rest: &[usize], ply: u32, leafd: u32, deeper: u32) -> f32 {
    if rest.is_empty() { return s.after_v(a, ply, leafd + 1); }
    let (mut sum, mut ne) = (0f32, 0u32);
    for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; } ne += 1;
        for (e, w) in [(1u64, 0.9f32), (2u64, 0.1f32)] { let y = a | e << (4 * i);
            let mut v = s.state_v(y, ply, leafd).unwrap_or(0.0);
            if let Some(&d) = rest.first() { let (z, r) = t.mv(y, d); if z != y { let c = r as f32 + pline(s, t, z, &rest[1..], ply, deeper, deeper); if c > v { v = c; } } }
            sum += w * v; } }
    if ne == 0 { 0.0 } else { sum / ne as f32 } }
/// image k (0 to 7) of the board under the symmetries of the square (a fixed permutation of the cells for each k)
fn sym(b: u64, k: usize) -> u64 { let mut o = 0u64;
    for r in 0..4 { for c in 0..4 { let (mut r2, mut c2) = (r, c); if k & 1 != 0 { c2 = 3 - c2; } if k & 2 != 0 { r2 = 3 - r2; } if k & 4 != 0 { std::mem::swap(&mut r2, &mut c2); }
        o |= ((b >> (4 * (4 * r2 + c2))) & 15) << (4 * (4 * r + c)); } } o }
/// recognisers of the technique book on the board turned so that its two upper rows read largest (the corner tile first):
/// [break: no legal move keeps the top row; locked: both upper rows full with no equal neighbours in a row; blocked: the top
/// row is full and its end is 4 times or more under a tile of the second row (shape() of rails.rs); carry: the tile sum is
/// within 64 under a multiple of 512 (a cascade of 512 or more is due); overdue: net::overdue]
const RECN: [&str; 5] = ["break", "locked", "blocked", "carry", "overdue"];
fn recog(b: u64, t: &Tables) -> [bool; 5] {
    let cell = |x: u64, i: usize| ((x >> (4 * i)) & 15) as u32;
    let key = |x: u64| (0..8).fold(0u64, |a, i| a << 4 | cell(x, i) as u64);
    let k = (0..8).max_by_key(|&k| key(sym(b, k))).unwrap(); let c = sym(b, k); let top = c & 0xFFFF;
    let brk = (0..4).all(|d| { let (z, _) = t.mv(b, d); z == b || sym(z, k) & 0xFFFF != top });
    let locked = |r: usize| (0..4).all(|i| cell(c, 4 * r + i) != 0) && (0..3).all(|i| cell(c, 4 * r + i) != cell(c, 4 * r + i + 1));
    let m2 = (4..8).map(|i| cell(c, i)).max().unwrap();
    [brk, locked(0) && locked(1), (0..4).all(|i| cell(c, i) != 0) && cell(c, 3) + 2 <= m2, tsum(b) % 512 >= 448, g2048::net::overdue(b)]
}
/// --skeep: the probability that after the next n new tiles the board `a` (after a move, turned by fn sym so that its two upper
/// rows read largest) is alive and has kept its formation, with best play for that alone. The formation is kept by a move when
/// the corner tile does not get smaller and the tile mass of the top row does not go down (a merge inside the top row or
/// into it keeps both; a drop or a slide of the corner tile does not). No evaluation; exact; a cache per root board.
fn kept(b: u64, x: u64) -> bool { let m = |y: u64| (0..4).map(|i| (1u64 << ((y >> (4 * i)) & 15)) & !1).sum::<u64>(); (x & 15) >= (b & 15) && m(x) >= m(b) }
// --shield: the exact chance that the board stays alive over k spawns after the afterstate x, with the survival-best move after each
// spawn. 1 when x has more than k empty cells (each spawn board then keeps an empty cell, so a move exists).
// CUT / OFF (Lean agent 2026-11-23, THEORY 9.86, pred/cutref.rs, copied for --tiebreak): OFF = no image has the largest tile in
// cell 0; CUT = in the snake frame of the largest key, the chain of 64 and up ends at E, E/2 is on the board but not in the next slot
fn tb_transpose(x: u64) -> u64 { let a1 = x & 0xF0F00F0FF0F00F0F; let a2 = x & 0x0000F0F00000F0F0; let a3 = x & 0x0F0F00000F0F0000;
    let a = a1 | (a2 << 12) | (a3 >> 12); let b1 = a & 0xFF00FF0000FF00FF; let b2 = a & 0x00FF00FF00000000; let b3 = a & 0x00000000FF00FF00; b1 | (b2 >> 24) | (b3 << 24) }
fn tb_fliph(b: u64) -> u64 { ((b & 0x000F000F000F000F) << 12) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0xF000F000F000F000) >> 12) }
fn tb_flipv(b: u64) -> u64 { (b << 48) | ((b << 16) & 0x0000FFFF00000000) | ((b >> 16) & 0x00000000FFFF0000) | (b >> 48) }
fn cutoff_flag(b: u64) -> bool {
    const SNAKE: [usize; 16] = [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12];
    let cell = |o: u64, i: usize| ((o >> (4 * i)) & 15) as u8; let mx = (0..16).map(|i| cell(b, i)).max().unwrap();
    let (t, v) = (tb_transpose(b), tb_flipv(b)); let tv = tb_flipv(t);
    let mut best: Option<[u8; 17]> = None;
    for o in [b, tb_fliph(b), v, tb_fliph(v), t, tb_fliph(t), tv, tb_fliph(tv)] { if cell(o, 0) != mx { continue; }
        let mut sn = [0u8; 16]; for k in 0..16 { sn[k] = cell(o, SNAKE[k]); }
        let mut lt = 1; while lt < 16 && sn[lt] >= 6 && sn[lt] < sn[lt - 1] { lt += 1; }
        let mut la = 1; while la < 16 && sn[la] > 0 && sn[la] < sn[la - 1] { la += 1; }
        let mut k = [0u8; 17]; k[0] = lt as u8; k[1] = la as u8; k[2..17].copy_from_slice(&sn[1..16]);
        if best.map_or(true, |bb| k > bb) { best = Some(k); } }
    let Some(k) = best else { return true };   // OFF
    let l = k[0] as usize; if l >= 16 { return false; }
    let end = if l == 1 { mx } else { k[l] }; let slot = k[l + 1]; let need = end - 1;
    (0..16).any(|i| cell(b, i) == need) && slot != need }
// Death-time head (networks agent 2026-11-26, scratchpad dth/head.py): logistic n-tuple model of "the game dies within 20 moves" on a board
// to move, fitted on the base traces without the 400 studied games. Weights from G2048_HEADW (f32: 17 tuples x 65536 on the canonical
// orientation, 17 empty-cell, 25 equal-pair and 17 sum-band weights, then the bias). head_after(x): the mean death probability over the spawns.
static HEADW: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
fn headw() -> &'static Vec<f32> { HEADW.get_or_init(|| { let p = std::env::var("G2048_HEADW").expect("--tiebreak head needs G2048_HEADW"); let d = std::fs::read(&p).unwrap();
    let v: Vec<f32> = d.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect(); assert_eq!(v.len(), 1114172, "head weights"); v }) }
const HP8: [[usize; 16]; 8] = [[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15], [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3], [3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12], [15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0], [0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15], [3, 7, 11, 15, 2, 6, 10, 14, 1, 5, 9, 13, 0, 4, 8, 12], [12, 8, 4, 0, 13, 9, 5, 1, 14, 10, 6, 2, 15, 11, 7, 3], [15, 11, 7, 3, 14, 10, 6, 2, 13, 9, 5, 1, 12, 8, 4, 0]];
const HTUP: [[usize; 4]; 17] = [[0, 1, 2, 3], [4, 5, 6, 7], [8, 9, 10, 11], [12, 13, 14, 15], [0, 4, 8, 12], [1, 5, 9, 13], [2, 6, 10, 14], [3, 7, 11, 15], [0, 1, 4, 5], [1, 2, 5, 6], [2, 3, 6, 7], [4, 5, 8, 9], [5, 6, 9, 10], [6, 7, 10, 11], [8, 9, 12, 13], [9, 10, 13, 14], [10, 11, 14, 15]];
fn head_logit(b: u64) -> f32 { let w = headw(); let c: [u64; 16] = std::array::from_fn(|i| (b >> (4 * i)) & 15);
    let (mut best, mut bk) = ([0u64; 16], 0u64);
    for (j, p) in HP8.iter().enumerate() { let mut k = 0u64; for i in 0..16 { k = (k << 4) | c[p[i]]; } if j == 0 || k > bk { bk = k; for i in 0..16 { best[i] = c[p[i]]; } } }
    let mut z = w[1114171];
    for (j, t) in HTUP.iter().enumerate() { z += w[j * 65536 + (best[t[0]] + 16 * best[t[1]] + 256 * best[t[2]] + 4096 * best[t[3]]) as usize]; }
    let e = c.iter().filter(|&&v| v == 0).count(); let mut m = 0usize;
    for r in 0..4 { for x in 0..3 { let (a, q) = (c[4 * r + x], c[4 * r + x + 1]); if a == q && a > 0 { m += 1; } let (a, q) = (c[4 * x + r], c[4 * x + r + 4]); if a == q && a > 0 { m += 1; } } }
    let ts: u64 = c.iter().filter(|&&v| v > 0).map(|&v| 1u64 << v).sum(); let sb = if ts < 16384 { 0 } else { ((ts - 16384) / 1024).min(16) as usize };
    z + w[17 * 65536 + e] + w[17 * 65536 + 17 + m.min(24)] + w[17 * 65536 + 42 + sb] }
fn head_after(x: u64) -> f32 { let (mut s, mut n) = (0f32, 0f32);
    for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } for (e, p) in [(1u64, 0.9f32), (2, 0.1)] { s += p / (1.0 + (-head_logit(x | (e << (4 * i)))).exp()); } n += 1.0; }
    if n == 0.0 { 1.0 } else { s / n } }
fn parse_tiebreak(x: &str) -> (u8, f32, u64, u64, u32, u32) { let p: Vec<&str> = x.split(':').collect();
    let m = match p[0] { "cut" => 0u8, "surv" => 1u8, "head" => 2u8, _ => panic!("--tiebreak MODE: cut, surv or head") };
    assert!(p.len() == if m == 0 { 4 } else { 6 }, "--tiebreak cut:M:LO:HI, surv:M:LO:HI:N:E or head:M:LO:HI:T:D (T, D in thousandths)");
    (m, p[1].parse().unwrap(), p[2].parse().unwrap(), p[3].parse().unwrap(), if m >= 1 { p[4].parse().unwrap() } else { 0 }, if m >= 1 { p[5].parse().unwrap() } else { 0 }) }
fn shield_surv(t: &Tables, x: u64, k: u32, m: &mut std::collections::HashMap<(u64, u32), f64>) -> f64 {
    let ne = count_empty(x); if ne > k { return 1.0; } if ne == 0 { return 0.0; }
    if let Some(&v) = m.get(&(x, k)) { return v; }
    let mut sv = 0.0;
    for i in 0..16 { if (x >> (4 * i)) & 15 != 0 { continue; } for (e, p) in [(1u64, 0.9), (2, 0.1)] { let b = x | (e << (4 * i));
        let best = (0..4).filter_map(|d| { let (y, _) = t.mv(b, d); if y == b { None } else if k == 1 { Some(1.0) } else { Some(shield_surv(t, y, k - 1, m)) } }).fold(0.0f64, f64::max);
        sv += p * best; } }
    let v = sv / ne as f64; m.insert((x, k), v); v }
fn fkeep(t: &Tables, a: u64, n: u32, memo: &mut std::collections::HashMap<(u64, u32), f32>) -> f32 {
    if n == 0 { return 1.0; }
    if let Some(&v) = memo.get(&(a, n)) { return v; }
    let (mut sum, mut ne) = (0f32, 0u32);
    for i in 0..16 { if (a >> (4 * i)) & 15 != 0 { continue; } ne += 1;
        for (tile, w) in [(1u64, 0.9f32), (2u64, 0.1f32)] { let b = a | tile << (4 * i); let mut best = 0f32;
            for d in 0..4 { let (x, _) = t.mv(b, d); if x == b || !kept(b, x) { continue; } let v = fkeep(t, x, n - 1, memo); if v > best { best = v; if best >= 1.0 { break; } } }
            sum += w * best; } }
    let v = if ne == 0 { 0.0 } else { sum / ne as f32 }; memo.insert((a, n), v); v }
/// for the board `b` to move: fkeep of each legal move (0 for a move that gives up the formation), in the directions of `b`
fn keep_of_moves(t: &Tables, b: u64, n: u32) -> [Option<f32>; 4] {
    let cell = |x: u64, i: usize| (x >> (4 * i)) & 15;
    let key = |x: u64| (0..8).fold(0u64, |a, i| a << 4 | cell(x, i));
    let k = (0..8).max_by_key(|&k| key(sym(b, k))).unwrap(); let c = sym(b, k);
    let mut memo = std::collections::HashMap::new(); let mut o = [None; 4];
    for d in 0..4 { let (x, _) = t.mv(b, d); if x == b { continue; } let cx = sym(x, k);
        o[d] = Some(if !kept(c, cx) { 0.0 } else { fkeep(t, cx, n, &mut memo) }); }
    o }
/// T1 (techniques agent 2026-11-20): the finished chain of board b. The largest tile must be in a corner. From it the ranks
/// m, m - 1, m - 2, ... are taken while each is on the board exactly once, is at least 2^floor, and its cell touches a cell
/// already taken. The nibble mask of these cells, or 0 when fewer than `minlen` are taken.
fn chain_mask(b: u64, floor: u64, minlen: usize, maxlen: usize) -> u64 {
    let e = |i: usize| (b >> (4 * i)) & 15;
    let m = (0..16).map(e).max().unwrap();
    if ![0usize, 3, 12, 15].iter().any(|&i| e(i) == m) || (0..16).filter(|&i| e(i) == m).count() != 1 { return 0; }
    let mut mask = 0u64; let mut n = 0usize; let mut v = m;
    while v >= floor && v > 0 && n < maxlen {
        let cs: Vec<usize> = (0..16).filter(|&i| e(i) == v).collect();
        if cs.len() != 1 { break; }
        let i = cs[0]; let (r, k) = (i / 4, i % 4);
        let touch = n == 0 || (r > 0 && (mask >> (4 * (i - 4))) & 15 != 0) || (r < 3 && (mask >> (4 * (i + 4))) & 15 != 0)
            || (k > 0 && (mask >> (4 * (i - 1))) & 15 != 0) || (k < 3 && (mask >> (4 * (i + 1))) & 15 != 0);
        if !touch { break; }
        mask |= 0xF << (4 * i); n += 1; v -= 1; }
    if n >= minlen { mask } else { 0 } }
use g2048::search::steer_key;
fn main() {
    if let Ok(f) = std::env::var("G2048_HEADTEST") { let d = std::fs::read(&f).unwrap();
        for c in d.chunks_exact(8) { let b = u64::from_le_bytes(c.try_into().unwrap()); println!("{:016x} {:.6} {:.6}", b, head_logit(b), head_after(b)); } return; }
    g2048::fastgpu::flight_pool();   // --gpuflight K: K games in flight (runs/speed_apply_gpuflight.py)
    let a: Vec<String> = std::env::args().collect();
    let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    // the start-up on threads (speed agent, 2026-11-20): the envelope table (--envpol) and the exact tables (--umask, --umaskrel,
    // --umaskrel2) are read on threads of their own from here, and joined where they were built before. Each is a pure function
    // of its files, so nothing else changes; the start-up was 4.9 s (warm page cache) to 9.2 s on the main thread alone.
    let um_open = |flag: &str| -> Vec<std::thread::JoinHandle<g2048::blku::UMask>> { a.iter().enumerate().filter(|(_, x)| *x == flag)
        .map(|(i, _)| { let d = a[i + 1].clone(); std::thread::spawn(move || g2048::blku::UMask::open(&d)) }).collect() };
    let (um_h, ur_h, ur2_h) = (um_open("--umask"), um_open("--umaskrel"), um_open("--umaskrel2"));
    // G2048_ENVLAZY=1 (data agent, 2026-11-21): the envelope table read on demand (src/repr_env.rs): mapped without
    // MAP_POPULATE, with MADV_RANDOM, and searched through the sidecar FILE.eix (layer starts and every 256th board), so a
    // player job holds the pages its lookups touch instead of 2.03 GB. The same records are searched, so the same moves.
    // Without a matching sidecar the old reader below is used.
    let envlz: Option<g2048::repr_env::EnvLazy> = if std::env::var("G2048_ENVLAZY").map_or(false, |v| v == "1") { opt("--envpol").and_then(|p| g2048::repr_env::EnvLazy::open(&p)) } else { None };
    let env_h = opt("--envpol").filter(|_| envlz.is_none()).map(|p| std::thread::spawn(move || {
        // the file is mapped read-only (MAP_PRIVATE | MAP_POPULATE) instead of read into a Vec: 0.1 s against 1.0 to 1.6 s for 2.03 GB.
        // Live files change only by mv, so the mapped inode stays as it was for the whole run.
        extern "C" { fn mmap(a: *mut u8, l: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8; }
        let f = std::fs::File::open(&p).unwrap(); let len = f.metadata().unwrap().len() as usize; assert!(len > 0 && len % 9 == 0, "--envpol: records of 9 bytes");
        let m = unsafe { mmap(std::ptr::null_mut(), len, 1, 2 | 0x8000, std::os::unix::io::AsRawFd::as_raw_fd(&f), 0) }; assert!(m as isize != -1, "--envpol: mmap failed");
        let v: &'static [u8] = unsafe { std::slice::from_raw_parts(m, len) };
        let n = v.len() / 9; let bd = |k: usize| u64::from_le_bytes(v[9 * k..9 * k + 8].try_into().unwrap());
        let s0 = g2048::net::tile_sum(bd(0));
        // the check of every record, in 8 slices on threads (each slice also checks its first record against the one before)
        let ch = n.div_ceil(8);
        std::thread::scope(|sc| { for c in 0..8 { let (lo, hi) = (c * ch, ((c + 1) * ch).min(n)); let bd = &bd;
            sc.spawn(move || { for k in lo..hi { assert!(v[9 * k + 8] < 4, "--envpol: a move is not 0 to 3");
                if k > 0 { let (x, y) = (bd(k - 1), bd(k)); let (sx, sy) = (g2048::net::tile_sum(x), g2048::net::tile_sum(y));
                    assert!(sy > sx || (sy == sx && y > x), "--envpol: the records are not sorted by tile sum, then by board"); } } }); } });
        // the first record of every layer: the records are sorted by layer, so a binary search per layer gives the starts of the old loop
        let lay = |k: usize| ((g2048::net::tile_sum(bd(k)) - s0) / 2) as usize; let lmax = lay(n - 1); let sx = s0 + 2 * lmax as u64;
        let mut st: Vec<usize> = (0..=lmax).map(|l| { let (mut a, mut b) = (0usize, n); while a < b { let m = (a + b) / 2; if lay(m) < l { a = m + 1 } else { b = m } } a }).collect();
        st.push(n);
        eprintln!("--envpol: {n} boards, {} layers, tile sums {s0} to {sx}, {:.2} GB in memory", st.len() - 1, v.len() as f64 / 1e9);
        (v, s0, st) }));
    let t = Tables::new();
    let games: u64 = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap();
    // --first K (architecture agent, 2026-11-23, group-sequential arms): play games K .. K + GAMES - 1 of the seed (pool board, spawn seed,
    // --follow trace and every log keep the absolute game number). The out file of K = 0, 1250, 2500, ... concatenated equals one run.
    let first: u64 = a.iter().position(|x| x == "--first").map_or(0, |i| a[i + 1].parse().expect("--first K"));
    let mut spec: Vec<(u64, u32)> = Vec::new();
    for (i, p) in a[5].split(',').enumerate() { if i == 0 { spec.push((0, p.parse().unwrap())); } else { let (s, q) = p.split_once(':').unwrap(); spec.push((s.parse().unwrap(), q.parse().unwrap())); } }
    let pool: Option<Vec<u64>> = opt("--pool").map(|p| std::fs::read(&p).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect());
    if let Some(p) = &pool { assert!(p.len() as u64 >= first + games, "the pool has {} boards", p.len()); }
    // --arms NAME:LO:DROPS (several allowed; architecture agent 2026-11-24, coordinator's order): K arms in one process. Every arm plays
    // the same GAMES games (the same numbers, pool boards and seeds) with the layers of DROPS left out (comma list of the names of
    // runs/player.sh PLAYER_DROP: a --umask table's base name, rel_NAME, rel2_NAME, frames, tbx, env; "-" for none) and, with --follow,
    // A's moves replayed under its own LO (0 = a full game). The K x GAMES games share one flight and one card client. --out gets the
    // K blocks in arm order; OUT's stem + ".NAME.out" gets each arm's own lines, which must equal a separate run of that arm (byte check).
    let arms: Vec<(String, u64, Vec<String>)> = a.iter().enumerate().filter(|(_, x)| *x == "--arms").map(|(i, _)| { let p: Vec<&str> = a[i + 1].splitn(3, ':').collect();
        assert!(p.len() == 3 && !p[0].is_empty(), "--arms NAME:LO:DROPS"); let lo: u64 = p[1].parse().expect("--arms: LO");
        assert!(lo % 1024 == 0 && lo <= 32768, "--arms: LO must be a multiple of 1024, at most 32768");
        (p[0].to_string(), lo, if p[2] == "-" || p[2].is_empty() { vec![] } else { p[2].split(',').map(|x| x.to_string()).collect() }) }).collect();
    let karms: u64 = arms.len().max(1) as u64;
    if !arms.is_empty() { for f in ["--trace", "--dump", "--srclog", "--rollout", "--slog", "--clog", "--dlog"] { assert!(!a.iter().any(|x| x == f), "--arms: not with {f}"); }
        let mut nm: Vec<&String> = arms.iter().map(|x| &x.0).collect(); nm.sort(); nm.dedup(); assert!(nm.len() == arms.len(), "--arms: two arms with one name"); }
    let net = if a.iter().any(|x| x == "--lazy") {
        let p = &pool.as_ref().expect("--lazy needs --pool")[..games as usize];
        assert!(p.iter().all(|&b| max_exp(b) == 14), "--lazy needs boards with a 16384 and no 32768");
        let ms = if a.iter().any(|x| x == "--dg") { 0 } else { p.iter().map(|&b| tsum(b)).min().unwrap() };
        let (net, tables) = Net::load_from_sum(&a[1], &a[2], ms);
        assert!(p.iter().all(|&b| tables.contains(&net.table_of(b))), "a start board reads a table that is not loaded");
        if a.iter().any(|x| x == "--dg") { assert!(p.iter().all(|&b| tables.contains(&net.table_of(g2048::net::gapdown(b)))), "a start board with its gap closed reads a table that is not loaded"); }
        eprintln!("lazy load: tables {tables:?} of {} (smallest tile sum of the pool {ms})", net.stages);
        net
    } else { Net::load(&a[1], &a[2]) };
    let net2: Option<Net> = opt("--luck2").map(|f| Net::load(&f, &a[2]));
    // --fold: the weights of both networks are relabelled in memory (runs/speed_apply_fold.py)
    let (net, net2) = if a.iter().any(|x| x == "--fold") { let (mut n, mut n2) = (net, net2); let t0 = std::time::Instant::now(); n.relabel(); if let Some(m) = n2.as_mut() { m.relabel(); }
        eprintln!("--fold: weights relabelled in {:.1} s", t0.elapsed().as_secs_f64()); (n, n2) } else { (net, net2) };
    let dump: Option<(u64, String)> = a.iter().position(|x| x == "--dump").map(|i| (a[i + 1].parse().unwrap(), a[i + 2].clone()));
    let cprob: f32 = opt("--cprob").map_or(0.0, |v| v.parse().unwrap());
    // --chain G (with --dump): the arrival also needs the tiles 2^G and above to be the full chain 2^G .. 2^14, each once
    let chain: u64 = opt("--chain").map_or(0, |v| v.parse().unwrap());
    // --blocks G:K (with --dump): the arrival also needs the tiles 2^G and above to be K pairwise distinct tiles
    let dblocks: Option<(u64, u64)> = opt("--blocks").map(|v| { let p: Vec<u64> = v.split(':').map(|x| x.parse().unwrap()).collect(); (p[0], p[1]) });
    // --goal G:K: the game stops as a success at the goal merge of level G (the tiles 2^G and above are no longer the
    // K distinct tiles of the start). The first two columns of a game line then count this event, not the 32768.
    let goal: Option<(u64, u64)> = opt("--goal").map(|v| { let p: Vec<u64> = v.split(':').map(|x| x.parse().unwrap()).collect(); (p[0], p[1]) });
    // with --goal the second column of a game line says if the goal merge was clean (Geo::clean, either tile 2^G taken as the new one)
    let ggeo: Option<Geo> = goal.map(|(g, k)| Geo::new(g as usize, k as usize));
    // --stoptile E: the game stops as a success as soon as a tile of 2^E or more stands on the board (a stage test)
    let stoptile: Option<u64> = opt("--stoptile").map(|v| v.parse().unwrap());
    // --stopmore E (architecture agent 2026-11-26, the st13c band table): the game stops as a success as soon as the board holds more
    // tiles of 2^E or more than its first board (E = 13: an 8192 made beside the 16384). Moves are not changed, only the game's end.
    let stopmore: Option<u64> = opt("--stopmore").map(|v| v.parse().unwrap());
    // the squeeze table, read into memory (G^10 numbers)
    let mut store: Vec<f32> = Vec::new();
    let sq: Option<Sq> = a.iter().position(|x| x == "--sq").map(|i| {
        use std::io::Read;
        let top: u64 = a[i + 2].parse().unwrap(); let n = ((top - 5) as usize).pow(10);
        store = vec![0.0f32; n];
        let bytes = unsafe { std::slice::from_raw_parts_mut(store.as_mut_ptr() as *mut u8, n * 4) };
        std::fs::File::open(&a[i + 1]).unwrap().read_exact(bytes).unwrap();
        Sq::new(top, store.as_mut_ptr(), &t, Some(&net))
    });
    // score-mode sliding tables: (key = top row | WA << 16 | WB << 20, policy file)
    let spols: Vec<(u64, SlidePol)> = a.iter().enumerate().filter(|(_, x)| *x == "--spol").map(|(i, _)| {
        let v: Vec<&str> = a[i + 1].splitn(4, ':').collect();
        let tp: Vec<u64> = v[0].chars().map(|c| c.to_digit(16).unwrap() as u64).collect(); assert_eq!(tp.len(), 4, "TOP is four hex digits");
        let (wa, wb): (u64, u64) = (v[1].parse().unwrap(), v[2].parse().unwrap());
        (tp[0] | tp[1] << 4 | tp[2] << 8 | tp[3] << 12 | wa << 16 | wb << 20, SlidePol::new(wb, [tp[0], tp[1], tp[2], tp[3]], wa, wb, v[3]))
    }).collect();
    let (tgames, tmoves) = (std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0));
    // --relax G:TABLE:EPS: on a board whose tiles 2^G and above are the distinct chain, the moves within EPS of the best
    // exact value of the blocks game (src/relax.rs, MATH.md Lemma 122) are kept, and the network search picks among them
    // Several --relax G:K:TABLE:EPS can be given: the first one whose model holds the board is used.
    // An optional fifth field LAMBDA: among the kept moves the pick is the largest of network score + LAMBDA x exact value
    // (the exchange rate between a win probability and points; 0 = the network score alone).
    // A seventh field 1: the table is used only on boards whose blocks are not home (Geo::home).
    // An eighth field THR: the table is used only on boards whose own exact value is below THR (boards in trouble).
    let rxs: Vec<(Geo, std::fs::File, f64, f32, bool, f32)> = a.iter().enumerate().filter(|(_, x)| *x == "--relax").map(|(i, _)| { let p: Vec<&str> = a[i + 1].split(':').collect();
        let mut geo = Geo::new(p[0].parse().unwrap(), p[1].parse().unwrap()); let f = std::fs::File::open(p[2]).unwrap(); geo.set_format(&f);
        if let Some(x) = p.get(5) { let x = x.strip_suffix('t').map(|y| { geo.tfree = true; y }).unwrap_or(x); geo.dirty = x.parse().unwrap(); }   // sixth field: the value of a goal merge that is not clean (suffix t: Geo::tfree)
        (geo, f, p[3].parse().unwrap(), p.get(4).map_or(0.0, |x| x.parse().unwrap()), p.get(6).map_or(false, |x| *x == "1"), p.get(7).map_or(2.0, |x| x.parse().unwrap())) }).collect();
    // --tb SPEC:POLICY[:MAXP] (several allowed): on a board of a frame solved by src/bin/tb.rs the stored move is played
    // --tb SPEC:POLICY[:MAXP[:LOW]]: LOW = a low-mask file of the frame (tb solve --low). A board whose bit is set is left
    // to the frames that follow in the list, or to the search (a probability table that sees little chance there).
    let tbs: Vec<(Tb, std::fs::File, Option<std::fs::File>)> = a.iter().enumerate().filter(|(_, x)| *x == "--tb").map(|(i, _)| { let p: Vec<&str> = a[i + 1].split(':').collect();
        (Tb::load(p[0], p.get(2).filter(|x| !x.is_empty()).map_or(usize::MAX, |x| x.parse().unwrap())), std::fs::File::open(p[1]).unwrap(), p.get(3).map(|x| std::fs::File::open(x).unwrap())) }).collect();
    let tbx = a.iter().any(|x| x == "--tbx");
    // --tbrel: a capped frame also plays the boards that are its boards up to a relabelling of the fixed tiles
    // (Tb::norm_rel), when no frame holds the board as it is
    let tbrel = a.iter().any(|x| x == "--tbrel");
    // G2048_FRAMEIX=1 (data agent's src/repr_frames.rs, folded in by the networks agent 2026-11-21): the frame probes ask
    // only the frames whose norm can be Some (62 ns against 380 ns a board, the same frames in the same order). The main
    // loop uses it only without --tbrel, because norm_rel reads every frame.
    let fix: Option<g2048::repr_frames::FrameIndex> = if std::env::var("G2048_FRAMEIX").map_or(false, |v| v == "1") && !tbs.is_empty() { Some(g2048::repr_frames::FrameIndex::new(tbs.iter().map(|x| &x.0))) } else { None };
    let tbr: Vec<&Tb> = tbs.iter().map(|x| &x.0).collect();
    let anyframe = |y: u64| -> bool { match &fix { Some(fx) => fx.first(&tbr, y).is_some(), None => tbs.iter().any(|x| x.0.norm(y).is_some()) } };
    // --tbrelmin E: the relabelled frame is used only when the smallest real tile on its fixed cells is 2^E or above
    let tbrelmin: u64 = opt("--tbrelmin").map_or(0, |x| x.parse().unwrap());
    let dg: Option<u64> = opt("--dg").map(|x| x.parse().unwrap());
    // --envpol: the file stays as it is in memory (9 bytes per board), with the first record of every layer (a layer =
    // one tile sum, layer index = (tile sum - first tile sum) / 2). A board is found by a binary search in its layer.
    let envpol: Option<(&'static [u8], u64, Vec<usize>)> = match &envlz { Some(e) => Some((e.v, e.s0, e.st.clone())), None => env_h.map(|h| h.join().unwrap()) };
    let envmove = |b: u64, sum: u64| -> Option<usize> { if let Some(e) = &envlz { return e.get(b, sum); } let (v, s0, st) = envpol.as_ref()?;
        if sum < *s0 { return None; } let l = ((sum - s0) / 2) as usize; if l + 1 >= st.len() { return None; }
        let (mut lo, mut hi) = (st[l], st[l + 1]);
        while lo < hi { let m = (lo + hi) / 2; let x = u64::from_le_bytes(v[9 * m..9 * m + 8].try_into().unwrap());
            if x == b { return Some(v[9 * m + 8] as usize); } if x < b { lo = m + 1; } else { hi = m; } }
        None };
    // moves from the table, other moves, games that left the table (a board to move was not in it), wins among these, games with a move played outside
    let ec: [AtomicU64; 5] = Default::default();
    let explicit = cprob > 0.0 || sq.is_some() || !spols.is_empty() || !rxs.is_empty() || !tbs.is_empty() || dg.is_some() || opt("--rollout").is_some() || envpol.is_some() || opt("--blkmask").is_some() || opt("--labmask").is_some() || opt("--umaskrel").is_some() || opt("--umaskrel2").is_some() || opt("--umask").is_some() || opt("--combo").is_some() || opt("--tabask").is_some() || opt("--tabtab").is_some() || opt("--lines").is_some() || opt("--survive").is_some();
    let envlast = a.iter().any(|x| x == "--envlast");
    let plyover: Option<u32> = opt("--plyover").map(|x| x.parse().unwrap()); let overskip = a.iter().any(|x| x == "--overskip");
    let rollout: Option<(usize, u32, f64, f64, bool)> = opt("--rollout").map(|x| { let p: Vec<&str> = x.split(':').collect();
        (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap(), p[3].parse().unwrap(), p.get(4) == Some(&"all")) });
    let (rob, rod) = (AtomicU64::new(0), AtomicU64::new(0));
    // --tfreeze FLOOR:MINLEN[:SUM] (technique T1, techniques agent 2026-11-20): from a tile sum of SUM (default 0), on a board whose
    // finished chain (fn chain_mask) holds MINLEN tiles or more, the search never moves a tile of the chain except by a merge
    // of at least 2^(FLOOR+1) points (the cascade), unless no other move is legal. Inside the look-ahead too.
    // MAXLEN (4th field, default 16): at most MAXLEN tiles of the chain are frozen, from the largest. SUMHI (5th field, default
    // none): no freeze from a tile sum of SUMHI. REL (6th field, default 0 = off): no freeze when the tile sum is within REL of
    // the next carry of the largest tile 2^m (2^(m+1) - sum <= REL): the squeeze before each carry, where the moves that break
    // the chain carry value in the look-ahead (REL 128 with the largest tile 16384 is SUMHI 32640).
    let tfreeze: Option<(u64, usize, u64, usize, u64, u64)> = opt("--tfreeze").map(|x| { let p: Vec<u64> = x.split(':').map(|v| v.parse().unwrap()).collect(); (p[0], p[1] as usize, p.get(2).copied().unwrap_or(0), p.get(3).copied().unwrap_or(16) as usize, p.get(4).copied().unwrap_or(u64::MAX), p.get(5).copied().unwrap_or(0)) });
    // --tfplus N (with --tfreeze): a board whose chain is frozen is searched N plies deeper than the other rules say (the
    // saving of the freeze spent on depth only where it is earned).
    let tfplus: u32 = opt("--tfplus").map_or(0, |x| x.parse().unwrap());
    let tfn = AtomicU64::new(0); let pafter = a.iter().any(|x| x == "--pafter");
    // --pstop D (techniques agent 2026-11-20, for short rollouts): a game counts as won when its tile sum reaches the tile sum of
    // its first board plus D (survival over the next D of tile sum)
    let pstop: Option<u64> = opt("--pstop").map(|x| x.parse().unwrap());
    // --tend SUM:PLY:CPROB (with T1, techniques agent 2026-11-20): from a tile sum of SUM the board is searched PLY plies deep
    // (at least the ply of the other rules) with the cut CPROB, by a second searcher. PLY must be 6 or more, so that its tables
    // (the class of 6 plies and more) are never shared with the searches of another cut.
    let tend: Option<(u64, u32, f32)> = opt("--tend").map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap()) });
    if let Some((_, tp, _)) = tend { assert!(tp >= 6, "--tend: PLY must be 6 or more"); }
    let ten = AtomicU64::new(0);
    // --cfull SUM:E:P (networks agent 2026-11-23, the coordinator's arm (a)): boards to move with a tile sum of SUM or more and at most
    // E empty cells are searched with cprob P (a second searcher on the CPU path, as --tend), so the rare spawn branches that kill
    // on full boards are searched in full. Other boards are unchanged. Off by default.
    // G2048_CFULL=SUM:E:P is the same option as an environment variable (for runs/seqarm.py --env, whose precheck runs without it).
    let cfull: Option<(u64, u32, f32)> = opt("--cfull").or_else(|| std::env::var("G2048_CFULL").ok()).map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap()) });
    let cfn = AtomicU64::new(0);
    // --cdanger L (networks agent 2026-11-23, arm (b)): with --cfull, the cfull searcher also has the danger term L (Search::danger).
    let cdanger: f32 = opt("--cdanger").map_or(0.0, |x| x.parse().unwrap());
    // --cdgate K (with --cfull, coordinator 2026-11-23): only roots with at most K + (ply - 1) empty cells go to the cfull searcher. A search
    // with ply - 1 spawns cannot reach a leaf with K or fewer empty cells from a root with more (moves never remove an empty cell), so with
    // --cdanger and K = 2 the other roots would see no danger term and stay on the main searcher.
    let cdgate: Option<u32> = opt("--cdgate").map(|x| x.parse().unwrap());
    // --shield SUM:K:EPS (networks agent 2026-11-24, round 3 idea 1, safe RL shielding): on a board with a tile sum of SUM or more where
    // some legal move leaves at most K empty cells, the exact death chance D_K of every legal afterstate is computed (K spawns, the
    // survival-best move after each, shield_surv). When the chosen move's D_K is above the smallest by more than EPS, the move becomes the
    // best-scored move by s.scores among those within EPS of the smallest. It changes no value; it removes unsafe moves. srclog code 8.
    let shield: Option<(u64, u32, f64)> = opt("--shield").map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap()) });
    let (shn, shc) = (AtomicU64::new(0), AtomicU64::new(0));
    // --tiebreak MODE:M:LO:HI[:N:E] (networks agent 2026-11-25, coordinator's order after net_221041: under about 700 points of 3-ply margin
    // the forced runner-up ties in wins): on a board where the search decided (no table, frame or other layer) with a tile sum in [LO, HI),
    // the legal moves whose search score is within M points of the best are candidates and the safest candidate is played (ties: the higher
    // score). MODE cut: safe = the afterstate is neither OFF nor CUT (Lean 9.86); the scores are asked only when the chosen afterstate is
    // flagged. MODE surv: safety = the exact chance to be alive after N new tiles (src/survive.rs), asked only when the chosen afterstate has
    // at most E empty cells and is below 1. srclog code 10. Also an arm option (--armopt NAME:tiebreak=...).
    let tiebreak: Option<(u8, f32, u64, u64, u32, u32)> = opt("--tiebreak").map(|x| parse_tiebreak(&x));
    let (tbrn, tbrc) = (AtomicU64::new(0), AtomicU64::new(0));
    // --tprep LO:HI:MARGIN (technique T4, techniques agent 2026-11-20, "consolidate before the carry"): on a board whose tile sum is
    // more than LO and at most HI under the next carry of its largest tile (2^(m+1) - sum in (LO, HI]) and where nothing else
    // chose, among the legal moves whose search score is within MARGIN points of the best, the move whose afterstate has the
    // most empty cells is played (ties: the higher score). Fewer loose tiles when the squeeze starts.
    let tprep: Option<(u64, u64, f32)> = opt("--tprep").map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap()) });
    let (tpn, tpc) = (AtomicU64::new(0), AtomicU64::new(0));
    // --tsteer LO:HI:MARGIN (techniques agent 2026-11-20, "aim the loose tiles at the tail"): on a board whose tile sum is more
    // than LO and at most HI under the next carry of its largest tile, and where nothing else chose, among the legal moves whose
    // search score is within MARGIN points of the best, the move whose afterstate has the highest steering key (fn steer_key,
    // counted up to 2) is played (ties: the higher score). Reason: from the entries at 32640, rollouts give 0.876 with key 2 or 3,
    // 0.808 with key 1 and 0.745 with key 0 (809 entries, 64 rollouts each).
    let tsteer: Option<(u64, u64, f32)> = opt("--tsteer").map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap()) });
    let (tsn, tsc) = (AtomicU64::new(0), AtomicU64::new(0));
    // --tcorner LO:HI:MARGIN (techniques agent 2026-11-20, "the 16384 stays in its corner", from agent D's traces): on a board whose
    // tile sum is in [LO, HI), and where nothing else chose, among the legal moves whose search score is within MARGIN points of the
    // best, a move whose afterstate holds its largest tile once and in a corner is preferred (ties: the higher score). Reason: 55% of
    // the 16384s are born on an edge cell and the rest leave the corner within a few boards; games where the 4096 then lands on the
    // corner side win 61.5 +- 4.5% against 71.3 +- 1.5%.
    // MINEXP (4th field, default 0): only while the largest tile is 2^MINEXP or more (14: after the 16384 carry, not on the 8192 before it)
    let tcorner: Option<(u64, u64, f32, u32)> = opt("--tcorner").map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap(), p.get(3).map_or(0, |v| v.parse().unwrap())) });
    let (tcn, tcc) = (AtomicU64::new(0), AtomicU64::new(0));
    // --tfeed LO:HI:MARGIN (techniques agent A 2026-11-21, "refill the far edge"): on a board whose tile sum is in [LO, HI), and where
    // nothing else chose, among the legal moves whose search score is within MARGIN points of the best, the move whose afterstate has
    // the most empty cells in the half of the board away from the chain line (fn far_empty) is played (ties: the higher score).
    let tfeed: Option<(u64, u64, f32)> = opt("--tfeed").map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap()) });
    let (tfdn, tfdc) = (AtomicU64::new(0), AtomicU64::new(0));
    // --tblock LO:HI:FRAC (techniques agent A 2026-11-21, tie-break toward the corner block): on a board whose tile sum is in [LO, HI),
    // where nothing else chose, among the legal moves whose search score is within FRAC times the best score of the best, a move whose
    // afterstate has the four largest tiles in the 2x2 corner block (block4f) is played (the best-scored such move); else the search move.
    let tblock: Option<(u64, u64, f32)> = opt("--tblock").map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap()) });
    let (tbkn, tbke, tbkc, tbkq) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
    // --topen LO:HI:FRAC:CAP (techniques agent A 2026-11-21, the record player's block opening, THEORY 11.22): on a board whose tile
    // sum is in [LO, HI), where nothing else chose, among the legal moves whose search score is within FRAC times the best score of
    // the best, the move whose afterstate is the fewest moves (no spawns, at most CAP, CAP + 1 beyond) from the 2x2 corner block is
    // played; ties go to the higher score, so the search move stands when no move gets closer.
    let topen: Option<(u64, u64, f32, u32)> = opt("--topen").map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap(), p[3].parse().unwrap()) });
    let (topn, topc) = (AtomicU64::new(0), AtomicU64::new(0));
    // --tkeep LO:HI (techniques agent A 2026-11-22, after the Lean agent's 3x3 root filter, THEORY 9.54): on a board whose tile sum is in
    // [LO, HI), where nothing else chose, the best-scored legal move whose afterstate keeps the largest tile in a corner with the
    // second-largest tile next to it on an edge is played; when no legal move does, the search move stands.
    let tkeep: Option<(u64, u64)> = opt("--tkeep").map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap()) });
    let (tkn, tkc, tkz) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
    let keeps = |y: u64| -> bool { let e = |i: usize| (y >> (4 * i)) & 15; let mut v: Vec<u64> = (0..16).map(e).collect(); v.sort_unstable_by(|a, b| b.cmp(a));
        let (m, s) = (v[0], v[1]);
        [(0usize, [1usize, 4]), (3, [2, 7]), (12, [13, 8]), (15, [14, 11])].iter().any(|&(c, nb)| e(c) == m && nb.iter().any(|&j| e(j) == s)) };
    let bdist = |x: u64, cap: u32| -> u32 { if g2048::search::block4f(x) { return 0; } let mut fr = vec![x];
        for d in 1..=cap { let mut nx = Vec::with_capacity(fr.len() * 4);
            for &s in &fr { for m in 0..4 { let (y, _) = t.mv(s, m); if y == s { continue; } if g2048::search::block4f(y) { return d; } nx.push(y); } }
            nx.sort_unstable(); nx.dedup(); fr = nx; }
        cap + 1 };
    let in_corner = |y: u64| -> bool { let m = max_exp(y) as u64; (0..16).filter(|&i| (y >> (4 * i)) & 15 == m).count() == 1 && [0usize, 3, 12, 15].iter().any(|&i| (y >> (4 * i)) & 15 == m) };
    // --form block[:LO:HI] (networks agent 2026-11-20, block formation): on a board with a tile sum in [LO, HI) (default 24576 to
    // 32768) where nothing else chose, the best-scored legal move whose afterstate keeps the four largest tiles as a 2x2 corner
    // block (fn block4) is played; if no move keeps the block, the search's move. Off = the same bytes as before.
    let form: Option<(u64, u64)> = opt("--form").map(|x| { let p: Vec<&str> = x.split(':').collect(); assert!(p[0] == "block", "--form: only block");
        if p.len() >= 3 { (p[1].parse().unwrap(), p[2].parse().unwrap()) } else { (24576, 32768) } });
    let (fmn, fmc, fmk) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
    // --layoff LO:HI: a tile-sum window. --layoff chain:M:T (techniques agent A's chain state): the largest tile is 2^M, and reading the
    // ranks down from it while each is present exactly once, the tail is 2^T (so with M 14 and T 11 the 1024 step: 16384, 8192, 4096, 2048
    // once each, the 1024 not yet made once)
    let laychain: Option<(u64, u64)> = opt("--layoff").filter(|x| x.starts_with("chain:")).map(|x| { let p: Vec<u64> = x[6..].split(':').map(|v| v.parse().unwrap()).collect(); assert!(p.len() == 2 && p[1] < p[0], "--layoff chain:M:T"); (p[0], p[1]) });
    // --tbfirst LO:HI:N (techniques agent A 2026-11-22): with a tile sum in [LO, HI) the first N frames of the --tb list are read
    // before the envelope and the masked tables (a diagnostic for the win-probability frames in the last build steps). Off = same bytes.
    let tbfirst: Option<(u64, u64, usize)> = opt("--tbfirst").map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap()) }); let tbfn = AtomicU64::new(0);
    let layoff: Option<(u64, u64)> = opt("--layoff").filter(|x| !x.starts_with("chain:")).map(|x| { let p: Vec<u64> = x.split(':').map(|v| v.parse().unwrap()).collect(); assert!(p.len() == 2 && p[0] < p[1], "--layoff LO:HI"); (p[0], p[1]) });
    let lofn = AtomicU64::new(0);
    let umm: Option<f32> = opt("--umm").map(|x| x.parse().unwrap()); let frm: Option<f32> = opt("--frm").map(|x| x.parse().unwrap()); let envm: Option<f32> = opt("--envm").map(|x| x.parse().unwrap());
    let (ummc, frmc, envmc) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
    // --aftershock LO:HI:N:ADD (techniques agent A 2026-11-24, STRATEGY round 3b idea 1, Omori's law): a tight visit starts at a full board with a legal
    // move and at most one merge, after a board that was not one. For N moves after a tight-visit start, boards with a tile sum in [LO, HI) are searched ADD plies deeper.
    // An optional fifth field P (techniques agent A 2026-11-24, round 3b, the coordinator's 'other response to the same window'): window boards go to a second
    // searcher with cprob P (on the flight path as the main one), so the rare spawn branches are searched to full depth there. ADD may be 0.
    let aftershock: Option<(u64, u64, u64, u32)> = opt("--aftershock").map(|x| { let p: Vec<u64> = x.split(':').take(4).map(|v| v.parse().unwrap()).collect(); (p[0], p[1], p[2], p[3] as u32) });
    let asprob: Option<f32> = opt("--aftershock").and_then(|x| x.split(':').nth(4).map(|v| v.parse().unwrap())); let asn = AtomicU64::new(0); let ascn = [AtomicU64::new(0), AtomicU64::new(0)];   // window boards decided by the search, and of those, boards where the deeper move differs from the move at the usual depth
    let plysum: Option<(u64, u64, u32)> = opt("--plysum").map(|x| { let p: Vec<u64> = x.split(':').map(|v| v.parse().unwrap()).collect(); assert!(p.len() == 3 && p[0] < p[1], "--plysum LO:HI:ADD"); (p[0], p[1], p[2] as u32) }); let psn = AtomicU64::new(0);
    let cornerout = a.iter().any(|x| x == "--cornerout"); let cornerum = a.iter().any(|x| x == "--cornerum"); let codump = std::env::var("G2048_CODUMP").is_ok(); let umdump = std::env::var("G2048_UMDUMP").is_ok(); let ummfirst = std::env::var("G2048_UMMFIRST").is_ok(); let reldump = std::env::var("G2048_RELDUMP").is_ok(); let p4luck: f64 = std::env::var("G2048_LUCKP4").ok().map_or(6554.0 / 65536.0, |v| v.parse().unwrap());   // the P(4) of the luck columns: the game draws (r & 0xFFFF) < 6554 (board.rs); G2048_LUCKP4=0.1 gives the old columns   // G2048_RELDUMP: print each move of the st11j (rel3) branch: game, move, board, advised mask, played move, search best   // G2048_UMMFIRST: --umm acts only on the first move of each game (one decision per pool board)   // G2048_UMDUMP: print each board where the search best move differs from the best allowed table move, with both scores   // G2048_CODUMP: print board, table afterstate, step-out afterstate of each fired gate
      // --cornerum: the same gate, on the moves of the --umask tables only (techniques agent A: uni8q and uni6x refuse the step-out)
    let (con, coc) = (AtomicU64::new(0), AtomicU64::new(0));
    // --blockstat (techniques agent 2026-11-20): the share of boards to move whose four largest tiles form the corner block (search.rs block4), by tile-sum band
    let blkstat = a.iter().any(|x| x == "--blockstat"); let blkc: Vec<AtomicU64> = (0..16).map(|_| AtomicU64::new(0)).collect();
    let plyempty: Vec<(u32, u32)> = opt("--plyempty").map_or(Vec::new(), |x| x.split(',').map(|p| { let (e, n) = p.split_once(':').unwrap(); (e.parse().unwrap(), n.parse().unwrap()) }).collect());
    let relm = AtomicU64::new(0);
    // --blkmask DIR: a move-mask table of the blocks game (blk --maskout). On a board of the table the search chooses
    // among the moves the table allows (within eps of the exact best move of the blocks game).
    let combo: usize = opt("--combo").map_or(0, |x| x.parse().unwrap()); let cwhen: usize = opt("--cwhen").map_or(2, |x| x.parse().unwrap()); let cmargin: f32 = opt("--cmargin").map_or(0.0, |x| x.parse().unwrap());
    let (cmt, cmb) = (AtomicU64::new(0), AtomicU64::new(0));
    // --cleaf D: chance layers under the boards of a line after its first new tile (default 0: one move and the network)
    let cleaf: u32 = opt("--cleaf").map_or(0, |x| x.parse().unwrap());
    // --lines P,P,.. [--lwhen E] [--lmargin M]: line proposers from the technique book. A pattern is a word over a (a direction),
    // A (its opposite), b (a perpendicular direction), B (its opposite); it stands for its 4 or 8 images under the symmetries
    // of the board: abA is the drop combination (down, left, up), aA the slide out and back, abAb the refill of an opened row
    // (slide, up, slide back, up), abab the feed (pack, press, pack, press). On a board with at most E empty cells where no
    // table answered, every move takes the best value over its ordinary search value and the lines that start with it (fn
    // pline: the new tiles averaged, the line can stop at every step). Another move than the search's is played when its
    // best line beats the best number of the search's move by M points.
    let lines: Vec<(usize, Vec<usize>)> = opt("--lines").map_or(Vec::new(), |x| { let mut v: Vec<(usize, Vec<usize>)> = Vec::new();
        for (pi, p) in x.split(',').enumerate() { for a0 in 0..4usize { for b0 in [a0 ^ 2, a0 ^ 3] {
            let q: Vec<usize> = p.chars().map(|c| match c { 'a' => a0, 'A' => a0 ^ 1, 'b' => b0, 'B' => b0 ^ 1, _ => panic!("--lines: letters a, A, b, B") }).collect();
            if !v.iter().any(|e| e.0 == pi && e.1 == q) { v.push((pi, q)); } } } }
        v });
    let lnames: Vec<String> = opt("--lines").map_or(Vec::new(), |x| x.split(',').map(|p| p.to_string()).collect());
    // --tabask MARGIN --tabtab FILE --tablayout FILE [--tabshapes NAMES] [--tabstages E,..] [--tabsums S,..] [--tabtiles K] [--tabpcut P]: a second
    // opinion from the learned small tables (src/fastplay.rs of the speed agent, the look-ahead of rails --v 31). On a board where the
    // search decides and at least one other move is within MARGIN of its best move (a close call), the tables value every move K tiles
    // ahead (default 6) with the cut P (default 1e-2); if their best move is one of the close moves and is not the search's first, it is
    // played. The tables break ties; they never overrule a clear choice. --tabmin S: only on boards with a tile sum of S or more.
    // --tabplay (with --tabtab, --tablayout, ..): where no table layer answers, the move is the small tables' best move K tiles ahead
    // instead of the network's search: the rule player on learned tables under the exact tables of the whole player. The share of the
    // moves that a layer answered is printed by band of tile sum.
    // --tabfrom A --tabto B: --tabplay only on boards with a tile sum from A to under B (the network's search elsewhere)
    let (tabfrom, tabto): (u64, u64) = (opt("--tabfrom").map_or(0, |x| x.parse().unwrap()), opt("--tabto").map_or(u64::MAX, |x| x.parse().unwrap())); let tabpn = AtomicU64::new(0);
    let tabcmp = a.iter().any(|x| x == "--tabcmp"); let cmpn: Vec<(AtomicU64, AtomicU64, AtomicU64, AtomicU64, AtomicU64)> = (0..32).map(|_| (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0))).collect();
    let losses = a.iter().any(|x| x == "--losses"); let lossv: std::sync::Mutex<Vec<(u64, u32, u32, u32)>> = std::sync::Mutex::new(Vec::new());
    let alw: Vec<(AtomicU64, AtomicU64, AtomicU64)> = (0..16).map(|_| (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0))).collect();
    let tabplay = a.iter().any(|x| x == "--tabplay"); const TB: [u64; 8] = [0, 16384, 23552, 26880, 28928, 30720, 31744, 32640];
    let tbn: Vec<(AtomicU64, AtomicU64)> = (0..8).map(|_| (AtomicU64::new(0), AtomicU64::new(0))).collect();
    let tabp: Option<(g2048::fastplay::TablePlayer, f32, usize, f64, u64)> = opt("--tabtab").map(|_| { let m = opt("--tabask").unwrap_or("-1".to_string()); let li = |k: &str, d: &str| opt(k).unwrap_or(d.to_string());
        let st: Vec<u32> = li("--tabstages", "11,12,13,14").split(',').map(|x| x.parse().unwrap()).collect(); let su: Vec<u64> = li("--tabsums", "").split(',').filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect();
        (g2048::fastplay::TablePlayer::load(&opt("--tabtab").expect("--tabask needs --tabtab"), &li("--tabshapes", "lines,squares,L,T,S"), &st, &su, &opt("--tablayout").expect("--tabask needs --tablayout")).unwrap(),
            m.parse().unwrap(), opt("--tabtiles").map_or(6, |x| x.parse().unwrap()), opt("--tabpcut").map_or(1e-2, |x| x.parse().unwrap()), opt("--tabmin").map_or(0, |x| x.parse().unwrap())) });
    let (tabn, tabc, tabm, tabns) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
    let lwhen: usize = opt("--lwhen").map_or(16, |x| x.parse().unwrap()); let lmargin: f32 = opt("--lmargin").map_or(0.0, |x| x.parse().unwrap());
    let lnt = AtomicU64::new(0); let lcnt: Vec<AtomicU64> = (0..lnames.len()).map(|_| AtomicU64::new(0)).collect();
    // --plyrec NAME:N,NAME:N,...: a board on which the recogniser NAME fires (fn recog: break, locked, blocked, carry, overdue)
    // is searched at least N plies deep. With --plyempty the deeper of the two is taken.
    let plyrec: Vec<(usize, u32)> = opt("--plyrec").map_or(Vec::new(), |x| x.split(',').map(|p| { let (n, d) = p.split_once(':').unwrap(); (RECN.iter().position(|r| *r == n).expect("--plyrec: break, locked, blocked, carry, overdue"), d.parse().unwrap()) }).collect());
    let recn: Vec<AtomicU64> = (0..5).map(|_| AtomicU64::new(0)).collect(); let deepn = AtomicU64::new(0);
    // --plygap X:N[:E]: a board with at most E empty cells (default: any) on which the best move of the search leads the second
    // by less than X points is searched N plies deep. The search names its own close calls; the first search is not lost
    // (its values stay in the tables of the search).
    // --plyiter X3,X4,..[:E]: the same trigger, one ply at a time: the board is searched one ply deeper as long as its search is still
    // a close call (lead under the threshold of that depth), one ply per threshold. Hard decisions get the time, the others stop early. With --cprob the deeper searches are pruned.
    let plyiter = opt("--plyiter").is_some(); let itern: Vec<AtomicU64> = (0..9).map(|_| AtomicU64::new(0)).collect(); let leafn = AtomicU64::new(0);
    // --plyiter takes a list: --plyiter X3,X4,..[:E]: to 4-ply when the 3-ply lead is under X3, on to 5-ply when the 4-ply lead is under X4, and so on.
    let iterx: Vec<f32> = opt("--plyiter").map_or(Vec::new(), |x| x.split(':').next().unwrap().split(',').map(|v| v.parse().unwrap()).collect());
    let plygap: Option<(f32, u32, u32)> = if plyiter { opt("--plyiter").map(|x| (iterx[0], spec[0].1 + iterx.len() as u32, x.split(':').nth(1).map_or(16, |e| e.parse().unwrap()))) }
        else { opt("--plygap").map(|x| { let v: Vec<&str> = x.split(':').collect(); (v[0].parse().unwrap(), v[1].parse().unwrap(), v.get(2).map_or(16, |e| e.parse().unwrap())) }) };
    let gapn = AtomicU64::new(0);
    let survn: u32 = opt("--survive").map_or(0, |x| x.parse().unwrap()); let seps: f32 = opt("--seps").map_or(0.02, |x| x.parse().unwrap()); let survall = a.iter().any(|x| x == "--survall");
    // --survemp E (techniques agent A 2026-11-21, near-death survival, after agent D's exact test): the --survive check fires only on boards with at most E empty cells (default 16: every board)
    let survemp: u32 = opt("--survemp").map_or(16, |x| x.parse().unwrap());
    let sgap: Option<f32> = opt("--sgap").map(|x| x.parse().unwrap()); let skeep = a.iter().any(|x| x == "--skeep");
    let (survt, survb) = (AtomicU64::new(0), AtomicU64::new(0)); let survc = [AtomicU64::new(0), AtomicU64::new(0)];
    // --slog FILE: one line per board where the blunder check changed the move: game, move number, board (hex), move it replaced, move played, survival of the four moves
    let slog = opt("--slog"); let slogv: std::sync::Mutex<Vec<(u64, u64, u64, usize, usize, [Option<f32>; 4])>> = std::sync::Mutex::new(Vec::new());
    // --dlog FILE: one line per board searched deeper than the base depth (by --plyempty or --plyrec) on which the deeper search
    // picks another move than the base search: game, move number, board (hex), move of the base search, move played
    // --srclog FILE (Lean agent 2026-11-23, a diagnostic, play unchanged): one line per move: game, move number, board (hex), afterstate (hex),
    // layer that chose the move (0 search, 1 masked table with one allowed move, 2 masked table that changed the search's move,
    // 3 masked table that kept it, 4 relabelled masked table, 5 frame, 6 envelope, 7 another layer), the masked table's index (9 = none)
    let srclog = opt("--srclog"); let srclogv: std::sync::Mutex<Vec<(u64, u64, u64, u64, u8, u8)>> = std::sync::Mutex::new(Vec::new());
    let dlog = opt("--dlog"); let dlogv: std::sync::Mutex<Vec<(u64, u64, u64, usize, usize)>> = std::sync::Mutex::new(Vec::new());
    // --clog FILE: one line per board where the proposer changed the move: game, board (hex), move of the search, move played, value of the search, value of the line
    let clog = opt("--clog"); let clogv: std::sync::Mutex<Vec<(u64, u64, usize, usize, f32, f32, usize)>> = std::sync::Mutex::new(Vec::new());
    // --blkfirst: the blocks table is asked before the --umask tables (default: after them)
    let blkfirst = a.iter().any(|x| x == "--blkfirst");
    // --blkchain: the blocks table is asked only when its blocks are exactly the tiles 16384, 8192, ... down, one of each
    // (its own rung of the last stage), not on any board with the same number of large tiles
    let blkchain = a.iter().any(|x| x == "--blkchain");
    let chainok = |b: u64, g: usize, k: usize| -> bool { let mut cnt = [0u8; 16]; for i in 0..16 { cnt[((b >> (4 * i)) & 15) as usize] += 1; }
        (g..16).all(|e| cnt[e] == if e + k > 14 && e <= 14 { 1 } else { 0 }) };
    let blkmask = opt("--blkmask").map(|d| g2048::blkt::BlkMask::open(&d)); let (bkm, bkd) = (AtomicU64::new(0), AtomicU64::new(0));
    // --labmask DIR (several allowed): the same for a table with labelled chain tiles (blkl --maskout). The first table that has advice wins.
    let labmasks: Vec<g2048::blkl::LabMask> = a.iter().enumerate().filter(|(_, x)| *x == "--labmask").map(|(i, _)| g2048::blkl::LabMask::open(&a[i + 1])).collect();
    // --umask DIR (several allowed): a table of the real game on listed arrangements (blku --maskout). Asked before the --labmask tables.
    let umasks: Vec<g2048::blku::UMask> = um_h.into_iter().map(|h| h.join().unwrap()).collect();
    // G2048_UMALT=I:DIR:MODE (architecture agent 2026-11-26): a second table DIR in the layout of --umask table I, asked with it.
    // MODE wide: DIR's set where it holds all of table I's set, else table I's. MODE rest: table I's set there, DIR's set everywhere
    // else (an entry of DIR where I has none, a set of DIR that leaves out a move of I's set, DIR empty where I has a set). MODE all:
    // DIR's set everywhere, as --umask DIR in place of table I. Off: the same bytes.
    let umalt: Option<(usize, g2048::blku::UMask, u8)> = std::env::var("G2048_UMALT").ok().filter(|v| !v.is_empty()).map(|v| { let p: Vec<&str> = v.splitn(3, ':').collect();
        assert!(p.len() == 3, "G2048_UMALT=I:DIR:wide|rest|all"); let i: usize = p[0].parse().expect("G2048_UMALT: I"); assert!(i < umasks.len(), "G2048_UMALT: no --umask table {i}");
        let md = match p[2] { "wide" => 0u8, "rest" => 1, "all" => 2, _ => panic!("G2048_UMALT: MODE is wide, rest or all") }; eprintln!("G2048_UMALT: table {i} with {} ({})", p[1], p[2]); (i, g2048::blku::UMask::open(p[1]), md) });
    let umforced = std::env::var("G2048_UMFORCED").map_or(false, |v| v == "1"); let umfc = AtomicU64::new(0);
    // --umloose LO:HI:E:M (networks agent 2026-11-24, coordinator's order): with G2048_UMFORCED, on a board with a tile sum in [LO, HI) and
    // at most E empty cells where a --umask table allows one legal move only, the search scores every legal move, and its best move is
    // played instead when it scores more than M above the table's move. The masks store allowed moves, not values, so a table's second
    // move cannot be read: this is the nearest test of "the one-move masks are wrong near the fill". srclog code 9 when the move changes.
    // G2048_UMLOOSE=LO:HI:E:M is the same option as an environment variable (for runs/seqarm.py --env, whose precheck runs without it).
    let umloose: Option<(u64, u64, u32, f32)> = opt("--umloose").or_else(|| std::env::var("G2048_UMLOOSE").ok()).map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap(), p[3].parse().unwrap()) });
    let (ulzn, ulzc) = (AtomicU64::new(0), AtomicU64::new(0));
    // --slotkeep LO:HI / G2048_SLOTKEEP=LO:HI (techniques agent A 2026-11-26, the 32512 arrival study, pattern 1): with G2048_UMFORCED, on a
    // board with a tile sum in [LO, HI) where 16384 8192 4096 2048 stand in order on an edge from a corner, the uni8q table allows one legal
    // move only and that move takes the 2048 out of its wall slot (the cell after the 4096), the uni6x table is asked; when its mask allows a
    // legal move that keeps the 2048 in the slot, that move is played (the best-scored by the search when there are several). srclog code 11.
    // G2048_SLOTLOG=1 prints "slotkeep GAME MOVE BOARD UNI8Q_MOVE PLAYED" per fire. Needs --umask tables named uni8q and uni6x.
    let slotkeep: Option<(u64, u64)> = opt("--slotkeep").or_else(|| std::env::var("G2048_SLOTKEEP").ok()).map(|x| { let p: Vec<&str> = x.split(':').collect(); (p[0].parse().unwrap(), p[1].parse().unwrap()) });
    let umnames: Vec<String> = a.iter().enumerate().filter(|(_, x)| *x == "--umask").map(|(i, _)| a[i + 1].trim_end_matches('/').rsplit('/').next().unwrap().to_string()).collect();
    let (sk8, sk6) = (umnames.iter().position(|n| n == "uni8q"), umnames.iter().position(|n| n == "uni6x"));
    if slotkeep.is_some() { assert!(sk8.is_some() && sk6.is_some() && umforced, "--slotkeep needs G2048_UMFORCED=1 and --umask tables uni8q and uni6x"); }
    let (skn, skc) = (AtomicU64::new(0), AtomicU64::new(0)); let sklog = std::env::var("G2048_SLOTLOG").is_ok();
    // G2048_ENVUM=1 (techniques agent A 2026-11-26, from the 32512 arrival study): the envelope table's stored move is not played when
    // the first --umask table with advice (the same order and arm filter as the masked-table step) leaves that move out of its mask.
    // The board then goes to the masked tables as if the envelope held none. srclog code 12. Not with G2048_BLIST or G2048_CHAINSTORE; with G2048_MSTORE the store answers for its table (uadv).
    let envum = std::env::var("G2048_ENVUM").map_or(false, |v| v == "1"); let (evn, evx) = (AtomicU64::new(0), AtomicU64::new(0));
    // G2048_DEATHVETO=P (techniques agent A 2026-11-26, the 16384 to 31743 loss study): with G2048_UMFORCED, when a masked table allows one
    // legal move and the board after it dies on the next spawn with probability P or more (no legal move after the spawn), while another
    // legal move never dies on the next spawn, the search's best of those safe moves is played. srclog code 13; G2048_DVLOG=1 prints each fire.
    let deathveto: Option<f64> = std::env::var("G2048_DEATHVETO").ok().map(|v| v.parse().unwrap()); let (dvn, dvc) = (AtomicU64::new(0), AtomicU64::new(0));
    let dvlog = std::env::var("G2048_DVLOG").is_ok();
    // G2048_DEATHVETOALL=1 (with G2048_DEATHVETO=P): the same check on the final move of every chooser (frames, envelope, search, tables
    // with several moves): if the move played dies on the next spawn with p >= P and a never-dying legal move exists, the search's best
    // safe move is played. srclog code 14.
    // G2048_DEATHVETOHI=S: both checks only on boards of tile sum under S (31744 keeps them out of the last stage, where uni8q and sq8y
    // gamble on the 10% survival with reason: 0 gained 1 lost on 9 last-stage fires of seed 30010).
    let dvhi: u32 = std::env::var("G2048_DEATHVETOHI").map_or(u32::MAX, |v| v.parse().unwrap());
    // G2048_S3VETO=GAP (tech A 2026-11-26): on the final move of every chooser, under G2048_DEATHVETOHI: if the move played survives the
    // next two spawns (g2048::survive::survival n = 2, exact) at least GAP below the best legal move, the search's best of the moves within
    // 0.02 of that best is played. srclog code 15; G2048_DVLOG prints "s3veto game move board newmove oldcode table s_played s_best p_next".
    // Census (window boards with at most 1 empty cell, 200 lost and 200 won games): gap >= 0.15 on 43 boards of 41 lost games, 0 of 432,889 won boards;
    // gaps of exactly 0.1 (a 4 spawn kills: 58 lost and 7 won boards) are a trade, so GAP = 0.15 (0.1 in f32 catches them).
    let s3veto: Option<f32> = std::env::var("G2048_S3VETO").ok().map(|v| v.parse().unwrap()); let (s3n, s3c) = (AtomicU64::new(0), AtomicU64::new(0));
    // G2048_TAILGUARD=FR (tech A 2026-11-26, the free11 loss study: 16384 8192 4096 and the 1024 on the snake path, no 2048): the snake
    // path is the boustrophedon from the 16384 corner along the chain wall; the tail is the last tile of the halving run 512, 256, ...
    // after the 1024, and the feeder cell is the next cell on the path. A final move (any chooser) that empties the feeder cell without
    // merging into the tail is replaced by the best-scored move that keeps the chain, does not empty it, dies on the next spawn no more
    // often, and scores within FR of the search's best (FR times its absolute value). srclog code 16; G2048_DVLOG prints each change.
    let tailguard: Option<f32> = std::env::var("G2048_TAILGUARD").ok().map(|v| v.parse().unwrap()); let (tgn, tgc) = (AtomicU64::new(0), AtomicU64::new(0));
    let snake = |b: u64| -> Option<([usize; 16], usize)> {
        let c = |i: usize| ((b >> (4 * i)) & 15) as u32;
        let mut mi = 0usize; for i in 0..16 { if c(i) > c(mi) { mi = i; } }
        if c(mi) != 14 || (0..16).any(|i| c(i) == 11) { return None; }
        let (r, cc) = ((mi / 4) as i32, (mi % 4) as i32); if !((r == 0 || r == 3) && (cc == 0 || cc == 3)) { return None; }
        let (dr, dc) = (if r == 0 { 1 } else { -1 }, if cc == 0 { 1 } else { -1 }); let at = |x: i32, y: i32| (x * 4 + y) as usize;
        let rows = c(at(r, cc + dc)) >= c(at(r + dr, cc));
        let mut p = [0usize; 16]; let mut n = 0;
        for k in 0..4 { let mut line = [0usize; 4]; for j in 0..4 { line[j as usize] = if rows { at(r + dr * k, cc + dc * j) } else { at(r + dr * j, cc + dc * k) }; }
            if k % 2 == 1 { line.reverse(); } for &q in &line { p[n] = q; n += 1; } }
        if c(p[0]) != 14 || c(p[1]) != 13 || c(p[2]) != 12 || c(p[3]) != 10 { return None; }
        let (mut h, mut v) = (0usize, 10u32); for &q in &p[4..] { if c(q) > 0 && c(q) + 1 == v { h += 1; v = c(q); } else { break; } }
        Some((p, 3 + h)) };
    let dvall = std::env::var("G2048_DEATHVETOALL").map_or(false, |v| v == "1"); let (dan, dac) = (AtomicU64::new(0), AtomicU64::new(0));
    let pdie = |a: u64| -> f64 { let e: Vec<usize> = (0..16).filter(|&i| (a >> (4 * i)) & 15 == 0).collect(); if e.is_empty() { return 1.0; } let n = e.len() as f64;
        e.iter().map(|&i| [(1u64, 0.9), (2u64, 0.1)].iter().map(|&(v, w)| { let x = a | (v << (4 * i)); if (0..4).all(|d| t.mv(x, d).0 == x) { w / n } else { 0.0 } }).sum::<f64>()).sum() };
    // G2048_ENVUMT=NAME[,NAME...]: the veto only when that first advising table is one of these (--umask directory names, for example uni8q)
    let envumt: Vec<usize> = std::env::var("G2048_ENVUMT").ok().map_or(Vec::new(), |v| v.split(',').map(|n| umnames.iter().position(|x| x == n).unwrap_or_else(|| panic!("G2048_ENVUMT: no --umask table {n}"))).collect());
    let slot_of = |x: u64| -> bool { const WL: [[usize; 4]; 8] = [[0, 1, 2, 3], [3, 2, 1, 0], [12, 13, 14, 15], [15, 14, 13, 12], [0, 4, 8, 12], [12, 8, 4, 0], [3, 7, 11, 15], [15, 11, 7, 3]];
        let c = |i: usize| (x >> (4 * i)) & 15; WL.iter().any(|l| c(l[0]) == 14 && c(l[1]) == 13 && c(l[2]) == 12 && c(l[3]) == 11) };
    let umply: Option<u32> = std::env::var("G2048_UMPLY").ok().and_then(|v| v.parse().ok());
    let umplyb: Option<(u64, u64)> = std::env::var("G2048_UMPLYB").ok().map(|v| { let (a, b) = v.split_once(':').expect("G2048_UMPLYB=LO:HI"); (a.parse().unwrap(), b.parse().unwrap()) });
    let umplyna: Option<Vec<usize>> = std::env::var("G2048_UMPLYNA").ok().map(|v| v.chars().map(|c| c.to_digit(10).expect("G2048_UMPLYNA: digits") as usize).collect());
    let ucnt: Vec<(AtomicU64, AtomicU64)> = umasks.iter().map(|_| (AtomicU64::new(0), AtomicU64::new(0))).collect();
    // G2048_CHAINSTORE=PATH:I (architecture agent 2026-11-24, coordinator's orders of 19:25 and 21:15): a chain store (src/chainstore.rs)
    // asked in the place of the I-th --umask table, after the tables before it (sq8y stays first). On a board with a tile sum in
    // G2048_CSWIN=LO:HI (default 32512:32848, the union's window at level 0, Lean) that the store holds (a stored value at the scale the
    // board resolves to through the gap shift; a bag read does not count), the move is the best 2-ply move over the store's values
    // (a child it does not hold reads its bag class or 0, as data's repr_store2ply), when that best value is above 0. Otherwise the
    // I-th table and the ones after it are asked as without the store, then the search.
    // G2048_CSCHECK=1: the store's move is found and compared with the move played without the store (the same bytes as no store).
    // G2048_CSDUMP=1: one line for each answered board where the I-th table advises and does not allow the store's move.
    let chainstore: Option<(g2048::chainstore::ChainStore, usize, u64, u64)> = std::env::var("G2048_CHAINSTORE").ok().map(|v| { let (p, i) = v.rsplit_once(':').expect("G2048_CHAINSTORE=PATH:I");
        let cs = g2048::chainstore::ChainStore::load(p).unwrap(); let i: usize = i.parse().expect("G2048_CHAINSTORE: a table number"); assert!(i < umasks.len(), "G2048_CHAINSTORE: no --umask table {i}");
        let (lo, hi) = std::env::var("G2048_CSWIN").ok().map_or((32512, 32848), |w| { let (x, y) = w.split_once(':').expect("G2048_CSWIN=LO:HI"); (x.parse().unwrap(), y.parse().unwrap()) });
        let (h, bg, n) = cs.bytes(); println!("luck | G2048_CHAINSTORE {p}: {n} boards in {} scales (d {}), {h} bytes of hash and values, {bg} of bags, asked in the place of --umask {i} on tile sums {lo} to {hi}", cs.sc.len(), cs.d); (cs, i, lo, hi) });
    // G2048_CSMASK=1 (coordinator 2026-11-25 02:20): the store gives an allowed set instead of a move, by the rule uni8q was built with
    // (blku::pass_v): best = the largest 2-ply value over the legal moves (0 if none is above 0); no advice unless best > vmin; the allowed
    // moves are the legal ones with a value >= best - eps (eps of the I-th table's meta.txt, in f32); no advice when that is every legal move.
    // A held board takes the store's answer in the I-th table's place (no advice: the tables after it are asked); a board it does not hold
    // asks the I-th table as without the store. Then the search picks inside the set as it does for a table.
    // G2048_CSMASK=2 (DEAD, -6.58 +- 0.30 on 8,192 pairs, 2026-11-25): as 1, and a legal move whose children are not all held stays allowed
    let csmode: u8 = std::env::var("G2048_CSMASK").ok().map_or(0, |v| v.parse().expect("G2048_CSMASK=1 or 2")); let csmask = csmode > 0;
    // G2048_CSALONE=1 (coordinator 2026-11-25): the store stands in for a table that is not loaded (PLAYER_DROP=uni8q, the store before the I-th
    // table as loaded): eps from G2048_CSEPS, vmin 0, and a board it does not hold or does not advise on asks the I-th table onward. Mask modes only.
    let csalone = std::env::var("G2048_CSALONE").map_or(false, |v| v == "1"); assert!(!csalone || csmask, "G2048_CSALONE needs G2048_CSMASK");
    // G2048_CSMASK=3 (data's finding, 2026-11-25): as 1, with every legal afterstate mean rounded to blku's u16 grid (pass_a_s stores it as
    // u16 and pass_v tests the decoded codes), so that the eps edge falls where uni8q's does
    // G2048_CSEPS=E: the store's tolerance in mask mode in place of the I-th table's eps (solve A's value grid and uni8q's differ by under one u16 step at the eps edge)
    let cseps: Option<f32> = std::env::var("G2048_CSEPS").ok().map(|v| v.parse().expect("G2048_CSEPS=E"));
    // mask counters (check mode): 0 both advise, the same set; 1 both advise, another set; 2 held, uni8q advises, the store not; 3 held, the
    // store advises, uni8q not; 4 held, neither; 5 not held, uni8q advises; 6 not held, uni8q not; 7 held and the played move in the store's set;
    // 8 held boards where G2048_CSMASK=2 kept a move only because its children are not all held
    let csm: Vec<AtomicU64> = (0..9).map(|_| AtomicU64::new(0)).collect();
    // G2048_CSFRINGE=PATH (data's request, 2026-11-25): a second chain store read for values only, on a child the store above has no value
    // for (boards below the cut); it never answers a decision, since held() reads the store above only
    let csfringe: Option<g2048::chainstore::ChainStore> = std::env::var("G2048_CSFRINGE").ok().map(|p| { let f = g2048::chainstore::ChainStore::load(&p).unwrap();
        let (h, bg, n) = f.bytes(); println!("luck | G2048_CSFRINGE {p}: {n} boards, {h} bytes of hash and values, {bg} of bags, read for values only"); f });
    // G2048_MSTORE=PATH:I (coordinator 2026-11-25, data's design): a mask store (chainstore build --code m4: a 4-bit mask stored as the value
    // mask/15, 28-bit fingerprint, one scale) in place of the I-th --umask table's advice. k = the least fsym(b, s) over s in 0..8; held: bit d2
    // allows move d2 on k, matched to b's moves by afterstate as UMask::advise does; not held: no advice. G2048_MSCHECK=1: the table's own advice
    // is played and compared with the store's; G2048_MSDUMP=1 (with the check): a line "msdump K MASK" for each board where the table advises
    // (the canonical board and the table's mask on it, in its own move frame), to build a test store.
    // several stores: G2048_MSTORE=PATH:I,PATH:J (each in the place of its own table; uni8q at 1 and uni6x at 3 in the live conf)
    let mstore: Vec<(g2048::chainstore::ChainStore, usize)> = std::env::var("G2048_MSTORE").ok().map_or(Vec::new(), |vs| vs.split(',').map(|v| { let (p, i) = v.rsplit_once(':').expect("G2048_MSTORE=PATH:I");
        let ms = g2048::chainstore::ChainStore::load(p).unwrap(); let i: usize = i.parse().expect("G2048_MSTORE: a table number"); assert!(i < umasks.len(), "G2048_MSTORE: no --umask table {i}");
        assert!(ms.code == 4, "G2048_MSTORE: {p} is not a mask store (--code m4)"); let (h, _, n) = ms.bytes(); println!("luck | G2048_MSTORE {p}: {n} boards, {h} bytes, in the place of --umask {i}"); (ms, i) }).collect());
    assert!((0..mstore.len()).all(|a| (0..a).all(|c| mstore[a].1 != mstore[c].1)), "G2048_MSTORE: two stores for one table");
    let mscheck = std::env::var("G2048_MSCHECK").map_or(false, |v| v == "1"); let msdump = std::env::var("G2048_MSDUMP").map_or(false, |v| v == "1"); let msmiss = std::env::var("G2048_MSMISS").map_or(false, |v| v == "1");
    let blist: Option<usize> = std::env::var("G2048_BLIST").ok().map(|v| v.trim_end_matches(":live").parse().expect("G2048_BLIST=I or I:live (a --umask table)"));
    let blive = std::env::var("G2048_BLIST").map_or(false, |v| v.ends_with(":live"));   // I:live: table I stays active, its mask is only shown
    if envum { assert!((blist.is_none() || blive) && chainstore.is_none(), "G2048_ENVUM: not with G2048_BLIST=I (I:live is allowed: every table advises as in play) or G2048_CHAINSTORE"); }   // 2026-11-26 21:50 (architecture agent): I:live allowed, for data's policy iteration under the stack5 player   // with G2048_MSTORE since 2026-11-26 (architecture agent): the veto asks uadv
    // G2048_F12=STORE[:HI] (architecture agent 2026-11-25, the coordinator's free12 test): data's free12 policy (repr_freesolve3, the
    // stage with the walls 16384 8192 4096 2048 and one 2048) as a mask store (chainstore maskbuild) keyed by the masked key: every cell
    // of 2048 and up set to 15, the least of the 8 turns. On a board with those walls and a tile sum under HI (default none) that the
    // store holds (tile sum 30742 and up), the stored move is played before every other source (tablebases, envelope, frames, tables,
    // search). The stored bits are ranks over the distinct keys of the afterstates of the legal moves, sorted ascending (data's rule):
    // bit r allows every legal move whose afterstate key is the r-th; the first such direction is played (moves that share a key are the
    // same masked afterstate up to a turn). srclog code 1 (forced), table 7. G2048_F12DUMP=1 prints "f12 BOARD KEY MASK" on held boards.
    let f12: Option<(g2048::chainstore::ChainStore, u64)> = std::env::var("G2048_F12").ok().filter(|v| !v.is_empty()).map(|v| {
        let (p, hi) = match v.rsplit_once(':') { Some((p, h)) if h.parse::<u64>().is_ok() => (p.to_string(), h.parse().unwrap()), _ => (v.clone(), u64::MAX) };
        let cs = g2048::chainstore::ChainStore::load(&p).unwrap(); eprintln!("G2048_F12: {p}, {} boards, tile sums under {hi}", cs.bytes().2); (cs, hi) });
    let f12dump = std::env::var("G2048_F12DUMP").map_or(false, |v| v == "1"); let f12n = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];
    // G2048_U6LOG=DIR[:I] (architecture agent 2026-11-25, a diagnostic, play unchanged): every played board that --umask table I
    // (default 3, uni6x in the live conf) can locate is a 16-byte record, appended at the end of its game to DIR/u6_SEED_FIRST_PID.bin:
    // u64 board, u8 the table's mask over the four moves (bit d: move d is in its set; 0: in its range but no entry), u8 the move
    // played (0 left .. 3 down as in t.mv, 9 none), u8 the --srclog source code, u8 the table that gave the move (9 none), u32 the
    // game number. Little endian, the records of one game in move order, games in the order they end.
    let u6log: Option<(std::sync::Mutex<std::fs::File>, usize)> = std::env::var("G2048_U6LOG").ok().filter(|v| !v.is_empty()).map(|v| {   // empty: off
        let (d, i) = match v.rsplit_once(':') { Some((d, i)) if i.parse::<usize>().is_ok() => (d.to_string(), i.parse::<usize>().unwrap()), _ => (v.clone(), 3) };
        assert!(i < umasks.len(), "G2048_U6LOG: no --umask table {i}"); assert!(arms.is_empty(), "G2048_U6LOG: not with --arms"); std::fs::create_dir_all(&d).unwrap();
        let p = format!("{d}/u6_{seed}_{first}_{}.bin", std::process::id()); eprintln!("G2048_U6LOG: table {i} into {p}");
        (std::sync::Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(&p).unwrap()), i) });
    if let Some(bi) = blist { assert!(bi < umasks.len() && pool.is_some(), "G2048_BLIST: needs --pool and a --umask table {bi}"); }
    // mask store counters (check): 0 both advise, the same set; 1 both advise, another set; 2 the store advises, the table not; 3 the table advises,
    // the board not held; 4 the table advises, the board held without a set; 5 neither advises
    let msc: Vec<Vec<AtomicU64>> = (0..mstore.len()).map(|_| (0..6).map(|_| AtomicU64::new(0)).collect()).collect();
    let cscheck = std::env::var("G2048_CSCHECK").map_or(false, |v| v == "1"); let csdump = std::env::var("G2048_CSDUMP").map_or(false, |v| v == "1");
    // 0 asked (in the window, no table before advised), 1 held, 2 answered, 3 full (every legal move's children read), 4 answered,
    // the I-th table advises and allows the move, 5 the same on full boards, 6 answered and the move played (check), 7 the same on
    // full boards, 8 value given up on full boards where the I-th table does not allow the move (1e-9 units), 9 store moves played,
    // 10 asked and not answered (passed on), 11 answered where the I-th table advises (check)
    let csc: Vec<AtomicU64> = (0..12).map(|_| AtomicU64::new(0)).collect();
    // --umaskrel DIR (several allowed): the same kind of table, read through the relabelling of three parked large tiles
    // (blku::rel3): one unit "make a 2048 beside three parked tiles" for every stage. Asked after the --umask tables.
    let urels: Vec<g2048::blku::UMask> = ur_h.into_iter().map(|h| h.join().unwrap()).collect();
    let urcnt: Vec<(AtomicU64, AtomicU64)> = urels.iter().map(|_| (AtomicU64::new(0), AtomicU64::new(0))).collect();
    // --umaskrel2 DIR (several allowed): a table read through the relabelling of two parked large tiles (blku::rel2)
    let urels2: Vec<g2048::blku::UMask> = ur2_h.into_iter().map(|h| h.join().unwrap()).collect();
    let urcnt2: Vec<(AtomicU64, AtomicU64)> = urels2.iter().map(|_| (AtomicU64::new(0), AtomicU64::new(0))).collect();
    // the layer masks of --arms (one arm with nothing left out without it): bit i of um, ur, ur2 leaves out the i-th --umask, --umaskrel,
    // --umaskrel2 table; fr the frames (as if no --tb and no --tbx were given), tbx the --tbx rule only, env the envelope table
    struct ArmMask { um: u64, ur: u64, ur2: u64, fr: bool, tbx: bool, env: bool, lo: Option<u64> }
    let bn = |flag: &str| -> Vec<String> { a.iter().enumerate().filter(|(_, x)| *x == flag).map(|(i, _)| std::path::Path::new(a[i + 1].trim_end_matches('/')).file_name().unwrap().to_string_lossy().to_string()).collect() };
    let (umn, urn, ur2n) = (bn("--umask"), bn("--umaskrel"), bn("--umaskrel2"));
    assert!(umn.len() <= 64 && urn.len() <= 64 && ur2n.len() <= 64);
    if !arms.is_empty() { assert!(cprob > 0.0, "--arms: needs --cprob (the luck's explicit mean must not depend on the layers)"); }
    let amask: Vec<ArmMask> = if arms.is_empty() { vec![ArmMask { um: 0, ur: 0, ur2: 0, fr: false, tbx: false, env: false, lo: None }] } else { arms.iter().map(|(nm, lo, ds)| {
        let mut m = ArmMask { um: 0, ur: 0, ur2: 0, fr: false, tbx: false, env: false, lo: Some(*lo) };
        for d in ds { let d = d.as_str();
            if let Some(i) = umn.iter().position(|x| x == d) { m.um |= 1 << i; }
            else if let Some(i) = d.strip_prefix("rel2_").and_then(|n| ur2n.iter().position(|x| x == n)) { m.ur2 |= 1 << i; }
            else if let Some(i) = d.strip_prefix("rel_").and_then(|n| urn.iter().position(|x| x == n)) { m.ur |= 1 << i; }
            else { match d { "frames" => { m.fr = true; m.tbx = true; }, "tbx" => m.tbx = true, "env" => m.env = true, _ => panic!("--arms {nm}: no layer {d} in this run (an arm can only leave layers out)") } } }
        eprintln!("--arms {nm}: LO {lo}, left out: {}", if ds.is_empty() { "-".to_string() } else { ds.join(",") }); m }).collect() };
    // --armopt NAME:FLAG=VALUE (several allowed; architecture agent 2026-11-24, coordinator's order): arm NAME plays with the search option
    // --FLAG VALUE in place of the run's own (VALUE "off" removes it). The flag is one token with the arm's name, so opt() of the run never
    // reads it. Only options that the game loop reads and the flight does not are allowed: cprob (must stay > 0), plyempty, plysum, cfull,
    // cdanger, cdgate, umloose, shield, tend, aftershock (ported from techA/src_t3 on 2026-11-24). A new option joins by a field of ArmVals, a line in the match below and a line at the top
    // of the game loop. Byte check: each arm equals a separate run with that option (N/armchk2.sh).
    struct ArmVals { cprob: f32, plyempty: Vec<(u32, u32)>, plysum: Option<(u64, u64, u32)>, cfull: Option<(u64, u32, f32)>, cdanger: f32, cdgate: Option<u32>,
        umloose: Option<(u64, u64, u32, f32)>, shield: Option<(u64, u32, f64)>, tend: Option<(u64, u32, f32)>, aftershock: Option<(u64, u64, u64, u32)>, asprob: Option<f32>, tiebreak: Option<(u8, f32, u64, u64, u32, u32)> }
    let armopts: Vec<(String, String, String)> = a.iter().enumerate().filter(|(_, x)| *x == "--armopt").map(|(i, _)| {
        let (nm, kv) = a[i + 1].split_once(':').expect("--armopt NAME:FLAG=VALUE"); let (k, v) = kv.split_once('=').expect("--armopt NAME:FLAG=VALUE");
        assert!(arms.iter().any(|x| x.0 == nm), "--armopt: no arm {nm}"); (nm.to_string(), k.trim_start_matches('-').to_string(), v.to_string()) }).collect();
    let avals: Vec<ArmVals> = (0..karms as usize).map(|k| { let mut v = ArmVals { cprob, plyempty: plyempty.clone(), plysum, cfull, cdanger, cdgate, umloose, shield, tend, aftershock, asprob, tiebreak };
        for (nm, f, x) in armopts.iter().filter(|o| arms.get(k).map_or(false, |a| a.0 == o.0)) { let off = x == "off"; let sp = |c: char| -> Vec<&str> { x.split(c).collect() };
            match f.as_str() {
                "cprob" => { v.cprob = x.parse().expect("--armopt cprob"); assert!(v.cprob > 0.0, "--armopt {nm}: cprob must stay > 0"); }
                "plyempty" => v.plyempty = if off { Vec::new() } else { x.split(',').map(|p| { let (e, n) = p.split_once(':').unwrap(); (e.parse().unwrap(), n.parse().unwrap()) }).collect() },
                "plysum" => v.plysum = if off { None } else { let p: Vec<u64> = x.split(':').map(|q| q.parse().unwrap()).collect(); assert!(p.len() == 3 && p[0] < p[1], "--plysum LO:HI:ADD"); Some((p[0], p[1], p[2] as u32)) },
                "cfull" => v.cfull = if off { None } else { let p = sp(':'); Some((p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap())) },
                "cdanger" => v.cdanger = if off { 0.0 } else { x.parse().unwrap() },
                "cdgate" => v.cdgate = if off { None } else { Some(x.parse().unwrap()) },
                "umloose" => v.umloose = if off { None } else { let p = sp(':'); Some((p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap(), p[3].parse().unwrap())) },
                "shield" => v.shield = if off { None } else { let p = sp(':'); Some((p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap())) },
                "tend" => { v.tend = if off { None } else { let p = sp(':'); Some((p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap())) }; if let Some((_, tp, _)) = v.tend { assert!(tp >= 6, "--tend: PLY must be 6 or more"); } }
                "aftershock" => { v.aftershock = if off { None } else { let p: Vec<u64> = x.split(':').take(4).map(|q| q.parse().unwrap()).collect(); Some((p[0], p[1], p[2], p[3] as u32)) };
                    v.asprob = if off { None } else { x.split(':').nth(4).map(|q| q.parse().unwrap()) }; },
                "tiebreak" => v.tiebreak = if off { None } else { Some(parse_tiebreak(x)) },
                _ => panic!("--armopt {nm}: {f} is not an arm option (allowed: cprob plyempty plysum cfull cdanger cdgate umloose shield tend aftershock tiebreak)") }
            eprintln!("--armopt {nm}: --{f} {x}"); }
        v }).collect();
    // --umaskrelmin S: the relabelled tables are asked only on boards of tile sum S and more
    let urelmin: u64 = opt("--umaskrelmin").map_or(0, |x| x.parse().unwrap());
    // --umaskreltop E: the relabelled tables are asked only on boards that hold a tile of 2^E or more (a tile sum alone
    // lets the carry before the 16384 through: its boards pass 16384 before the tile exists)
    let ureltop: u64 = opt("--umaskreltop").map_or(0, |x| x.parse().unwrap());
    let topok = |b: u64| ureltop == 0 || (0..16).any(|i| (b >> (4 * i)) & 15 >= ureltop);
    let labdirs: Vec<String> = a.iter().enumerate().filter(|(_, x)| *x == "--labmask").map(|(i, _)| a[i + 1].clone()).collect();
    let labcnt: Vec<(AtomicU64, AtomicU64)> = labmasks.iter().map(|_| (AtomicU64::new(0), AtomicU64::new(0))).collect();
    let dgm = AtomicU64::new(0); let dgjam = a.iter().any(|x| x == "--dgjam"); let dgover = a.iter().any(|x| x == "--dgover");
    let t0 = std::time::Instant::now();
    let (done, wins) = (AtomicU64::new(0), AtomicU64::new(0)); let step = (games / 32).max(8);
    // --trace FILE: every board to move of every game (u64, game after game, a zero word after each game)
    let trace = opt("--trace");
    // --tracex (with --trace): the afterstate of every move and the last board of the game are written too
    // (b0 x0 b1 x1 ... bT xT b_last 0), for src/bin/luckcol.rs (runs/speed_apply_tracex.py)
    let tracex = a.iter().any(|x| x == "--tracex");
    // --follow TRACE:OUT:LO (scheduling agent, 2026-11-23, STRATEGY round 2 idea 2): arm B replays arm A's moves from A's
    // --trace --tracex file on every board with a tile sum under LO and searches only from LO on. The spawns come from the
    // game's own generator, as in a full run, and each replayed board is checked against A's trace. The luck bands under LO
    // (LO a multiple of 1024) are copied from A's --out file. The result equals a full run of B only if B plays as A on every
    // board under LO (same seeds, same start boards, same luck options): a byte check against a full run proves it per arm.
    let follow: Option<(Vec<Vec<u64>>, Vec<Vec<f64>>, u64)> = opt("--follow").map(|f| { let p: Vec<&str> = f.split(':').collect();
        let lo: u64 = p[2].parse().unwrap(); assert!(lo % 1024 == 0 && lo <= 32768, "--follow: LO must be a multiple of 1024, at most 32768");
        // 2026-11-24 (scheduling agent): only the part of each game the replay reads is kept. The replay reads the pairs
        // (board, afterstate) while the board's tile sum is under LO (the largest LO of --follow and --arms), and the tile sum
        // grows along a game, so each game is cut at its first board at or above that LO. The file is streamed (no copy of it
        // in memory). Same moves and bytes; a base of own16384 followed at 16384 kept 766 MB per client for 0 replayed moves.
        let lomax = arms.iter().map(|x| x.1).fold(lo, u64::max);
        let (mut gs, mut cur): (Vec<Vec<u64>>, Vec<u64>) = (Vec::new(), Vec::new()); let mut keep = first == 0 && games > 0;   // only the games this process plays (first .. first + games) keep their trace (scheduling agent's lead, 2026-11-24)
        { use std::io::Read; let mut r = std::io::BufReader::with_capacity(1 << 22, std::fs::File::open(p[0]).unwrap()); let mut w = [0u8; 8];
          while r.read_exact(&mut w).is_ok() { let x = u64::from_le_bytes(w);
            if x == 0 { cur.shrink_to_fit(); gs.push(std::mem::take(&mut cur)); keep = ((gs.len() as u64) >= first && (gs.len() as u64) < first + games); }
            else if keep { if cur.len() % 2 == 0 && tsum(x) >= lomax { keep = false; } else { cur.push(x); } } } }
        let ls: Vec<Vec<f64>> = std::fs::read_to_string(p[1]).unwrap().lines().map(|l| l.split_whitespace().skip(4).take(2 * NB).map(|v| v.parse().unwrap()).collect()).collect();
        assert!(gs.len() as u64 >= first + games && ls.len() as u64 >= first + games, "--follow: fewer games in A's files than asked");
        (gs, ls, lo) });
    let (fln, flm) = (AtomicU64::new(0), AtomicU64::new(0));
    assert!(arms.iter().all(|x| x.1 == 0) || follow.is_some(), "--arms: an arm with LO > 0 needs --follow");
    // --score FILE: no games. Every line of FILE holds a board (the first word of 16 hex digits, so a --clog file can be read);
    // the line is printed again with its number of empty cells, the five recognisers of fn recog (0 or 1 each) and the search score of each direction (left, right, up, down; nan for an illegal move) at the
    // depth PLY. For judging the moves of a proposer with a deeper search or with another network.
    let scorecut = a.iter().any(|x| x == "--scorecut");
    if let Some(f) = opt("--score") { let ply = spec[0].1;
        let ls: Vec<String> = std::fs::read_to_string(&f).unwrap().lines().map(|l| l.to_string()).collect();
        let out: Vec<String> = ls.par_iter().map(|l| { let b = l.split_whitespace().find(|w| w.len() == 16 && w.chars().all(|c| c.is_ascii_hexdigit())).map(|w| u64::from_str_radix(w, 16).unwrap()).expect("--score: no board on a line");
            // --scorecut (techniques agent 2026-11-20): the score uses the play rules too, --cprob and --plyempty (off: no cut, depth PLY)
            let mut s = Search::new(&net, &t); let mut ply = ply; if scorecut { s.cprob = cprob; ply = plyempty.iter().find(|p| p.0 == count_empty(b) as u32).map_or(ply, |p| p.1); }
            let sc = s.scores(b, ply);
            let rc = recog(b, &t); let l = format!("{} {} {}", l, count_empty(b), rc.iter().map(|&x| if x { '1' } else { '0' }).collect::<String>());
            format!("{} | {}", l, sc.iter().map(|x| x.map_or("nan".to_string(), |v| format!("{:.1}", v))).collect::<Vec<_>>().join(" ")) }).collect();
        for l in out { println!("{l}"); }
        return; }
    // --label IN OUT [--labmin E] [--labmax E] [--labevery N]: no games. IN holds boards to move (u64; zero words are skipped). For every N-th board whose
    // largest tile is between 2^labmin and 2^labmax (default 13 and 14), the search at depth PLY scores each legal move; OUT gets one record of 16 bytes per
    // legal move (with --cprob and --plyempty as in play, networks agent 2026-11-20): the board after the move (u64), the value of that board = score - reward of the move (f32: the points still to come, as the network
    // and its look-ahead see them), and a u32: the reward of the move, with bit 31 set on the first record of a board. For teaching small tables.
    if let Some(f) = opt("--label") { let ply = spec[0].1; let out = a[a.iter().position(|x| x == "--label").unwrap() + 2].clone();
        let (lo, hi, ev): (u32, u32, usize) = (opt("--labmin").map_or(13, |x| x.parse().unwrap()), opt("--labmax").map_or(14, |x| x.parse().unwrap()), opt("--labevery").map_or(1, |x| x.parse().unwrap()));
        let bs: Vec<u64> = std::fs::read(&f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0 && (lo..=hi).contains(&max_exp(b))).step_by(ev).collect();
        let walk: usize = opt("--labwalk").map_or(0, |x| x.parse().unwrap());
        use std::io::Write; let mut w = std::io::BufWriter::new(std::fs::File::create(&out).unwrap()); let (mut nb, mut nr) = (0u64, 0u64);
        for ch in bs.chunks(1 << 18) {
            // --labwalk K: after each board, K steps of a random legal move and a random tile; every board on the way is labelled too (the
            // boards a look-ahead reads: several tiles away from the game, down any move)
            let r: Vec<Vec<(u64, f32, u32)>> = ch.par_iter().map(|&b0| { let mut s = Search::new(&net, &t); s.cprob = cprob; let mut o = Vec::with_capacity(4 * (walk + 1)); let mut b = b0; let mut rng = Rng(b0 ^ 0x9E3779B97F4A7C15);
                for k in 0..=walk { let pl = plyempty.iter().find(|p| p.0 == count_empty(b) as u32).map_or(ply, |p| p.1); let sc = s.scores(b, pl); let mut first = true; let mut legal = [0usize; 4]; let mut nl = 0;
                    for d in 0..4 { if let Some(v) = sc[d] { let (x, r) = t.mv(b, d); o.push((x, v - r as f32, r | if first { 1 << 31 } else { 0 })); first = false; legal[nl] = d; nl += 1; } }
                    if nl == 0 || k == walk { break; } let (x, _) = t.mv(b, legal[rng.below(nl as u32) as usize]); b = spawn(x, &mut rng); if max_exp(b) > hi { break; } } o }).collect();
            for o in &r { nb += o.iter().filter(|x| x.2 >> 31 == 1).count() as u64; for &(x, v, r) in o { w.write_all(&x.to_le_bytes()).unwrap(); w.write_all(&v.to_le_bytes()).unwrap(); w.write_all(&r.to_le_bytes()).unwrap(); nr += 1; } } }
        w.flush().unwrap(); println!("luck --label | {} boards of {} (largest tile 2^{} to 2^{}, every {}) | {} boards with a move, {} records in {} | {:.0} s", bs.len(), f, lo, hi, ev, nb, nr, out, t0.elapsed().as_secs_f64());
        return; }
    let flight = g2048::fastgpu::Flight::from_args_folded(&net, &a[2], net.fsh());
    // G2048_NETDROP=1 (architecture agent, 2026-11-21): no CPU path of the flight player reads the main network after the upload
    // (measured: 500 games from empty, no read, same bytes), so its host pages go back (about 1.1 GB less at the peak)
    if flight.is_some() && std::env::var("G2048_NETDROP").map_or(false, |v| v == "1") { let n = net.w.drop_host(); eprintln!("G2048_NETDROP: {:.0} MB of mapping given back", n as f64 / 1e6); }
    let r: Vec<(bool, bool, u64, u64, [f64; NB], [f64; NB], Option<u64>, u64, Vec<u64>)> = g2048::fastgpu::par_games(games * karms, flight, |g0| { let g = g0 % games + first; let am = &amask[(g0 / games) as usize];
        let av = &avals[(g0 / games) as usize]; let (cprob, plysum, cfull, cdanger, cdgate, umloose, shield, tend, aftershock, asprob) = (av.cprob, av.plysum, av.cfull, av.cdanger, av.cdgate, av.umloose, av.shield, av.tend, av.aftershock, av.asprob); let plyempty = &av.plyempty; let tiebreak = av.tiebreak;
        let leaves0 = g2048::search::LEAVES.with(|l| l.get());
        let mut s = Search::new(&net, &t); s.cprob = cprob; s.sq = sq.as_ref();
        let s = g2048::fastgpu::GS::new(s, flight);
        let s_end = tend.map(|(_, _, c)| { let mut e = Search::new(&net, &t); e.cprob = c; e.sq = sq.as_ref(); g2048::fastgpu::GS::new(e, None) });
        let s_as = asprob.map(|c| { let mut e = Search::new(&net, &t); e.cprob = c; e.sq = sq.as_ref(); g2048::fastgpu::GS::new(e, flight) });
        let s_cf = cfull.map(|(_, _, c)| { let mut e = Search::new(&net, &t); e.cprob = c; e.danger = cdanger; e.sq = sq.as_ref(); g2048::fastgpu::GS::new(e, None) });
        let (gs_, pi) = (g, g as usize);
        let sp = |x: u64, rng: &mut Rng| -> u64 { spawn(x, rng) };
        let (mut rng, mut b) = match &pool {
            // --pafter (techniques agent 2026-11-20, for rollouts of a move): the pool boards are afterstates, a game starts with a new tile
            Some(p) if pafter => { let mut rng = Rng(seed ^ ((gs_ + 1) * 0x9E3779B97F4A7C15)); let b = sp(p[pi], &mut rng); (rng, b) },
            Some(p) => (Rng(seed ^ ((gs_ + 1) * 0x9E3779B97F4A7C15)), p[pi]),
            None => { let mut rng = Rng(seed ^ (gs_ * 0x9E3779B97F4A7C15)); let b = new_game(&mut rng); (rng, b) } };
        let (mut score, mut moves) = (0u64, 0u64); let (mut la, mut lr) = ([0f64; NB], [0f64; NB]);
        let msmc = std::cell::Cell::new(0u32);   // G2048_MSMISS in play: the store misses of this move, 5 bits a store (1 | the table's mask << 1)
        let mut won = false; let mut arrived: Option<u64> = None; let mut tm = 0u64; let mut tr: Vec<u64> = Vec::new(); let mut u6r: Vec<u8> = Vec::new();
        let (mut em, mut eo, mut eleft) = (0u64, 0u64, false); let mut lastk = [0u8; 50]; let mut lastm = [0u8; 50];
        let pstop_at = pstop.map(|d| tsum(b) + d);
        let more_at = stopmore.map(|e| (0..16).filter(|&i| (b >> (4 * i)) & 15 >= e).count());
        let (mut asl, mut asp): (Option<u64>, bool) = (None, false); let mut aswin: u32; let mut asin: bool;   // --aftershock: the last tight-visit start, the previous board was tight
        if let Some((gs, ls, lo)) = &follow { let lo = &am.lo.unwrap_or(*lo); let tg = &gs[g as usize]; let mut i = 0usize;
            while i + 1 < tg.len() && tsum(b) < *lo {
                assert!(tg[i] == b, "--follow: game {g}, move {moves}: the board is not the one in A's trace");
                let x = tg[i + 1]; let d = (0..4).find(|&d| { let z = t.mv(b, d).0; z != b && z == x }).expect("--follow: A's afterstate is no move of the board");
                if trace.is_some() { tr.push(b); if tracex { tr.push(x); } }
                score += t.mv(b, d).1 as u64; moves += 1; b = sp(x, &mut rng); i += 2; }
            for k in 0..((*lo >> 10) as usize).min(NB) { la[k] = ls[g as usize][k]; lr[k] = ls[g as usize][NB + k]; }
            fln.fetch_add(1, Relaxed); flm.fetch_add(moves, Relaxed); }
        loop {
            if max_exp(b) >= 15 { won = true; break; }
            if let Some(ps) = pstop_at { if tsum(b) >= ps { won = true; break; } }
            let sum = tsum(b);
            if let Some((g, k)) = goal { if !blocks_ok(b, g, k) { won = true; break; } }
            if let Some(e) = stoptile { if (0..16).any(|i| (b >> (4 * i)) & 15 >= e) { won = true; break; } }
            if let (Some(e), Some(m0)) = (stopmore, more_at) { if (0..16).filter(|&i| (b >> (4 * i)) & 15 >= e).count() > m0 { won = true; break; } }
            if let Some((ds, _)) = &dump { if sum >= *ds && chain_ok(b, chain) && dblocks.map_or(true, |(g, k)| blocks_ok(b, g, k)) { arrived = Some(b); break; } }
            let ply = spec.iter().rev().find(|e| sum >= e.0).unwrap().1;
            let ply = if plyempty.is_empty() { ply } else { let ne = count_empty(b) as u32; plyempty.iter().find(|p| p.0 == ne).map_or(ply, |p| p.1) };
            let ply0 = spec.iter().rev().find(|e| sum >= e.0).unwrap().1;
            let ply = if plyrec.is_empty() { ply } else { let rc = recog(b, &t); let mut p = ply;
                for (i, n) in plyrec.iter() { if rc[*i] { recn[*i].fetch_add(1, Relaxed); if *n > p { p = *n; } } } p };
            let ply = match plygap { Some((x, n, e)) if ply < n && count_empty(b) <= e => { let mut p = ply;
                    // --plyiter: one ply more as long as the search of the board is still a close call; --plygap: straight to N
                    loop { let sc = s.scores(b, p);
                        let (mut b1, mut b2) = (f32::MIN, f32::MIN); for d in 0..4 { if let Some(q) = sc[d] { if q > b1 { b2 = b1; b1 = q; } else if q > b2 { b2 = q; } } }
                        let x = if plyiter { iterx[((p - ply) as usize).min(iterx.len() - 1)] } else { x };
                        if !(b2 > f32::MIN && b1 - b2 < x) { break; }
                        if p == ply { gapn.fetch_add(1, Relaxed); }
                        p = if plyiter { p + 1 } else { n }; itern[(p as usize).min(8)].fetch_add(1, Relaxed);
                        if p >= n { break; } }
                    p }, _ => ply };
            if ply > ply0 { deepn.fetch_add(1, Relaxed);
                if dlog.is_some() { if let (Some((_, _, d3, _)), Some((_, _, d4, _))) = (s.choose_v(b, ply0), s.choose_v(b, ply)) { if d3 != d4 { dlogv.lock().unwrap().push((g, moves, b, d3, d4)); } } } }
            let od = plyover.is_some() && g2048::net::overdue(b); let ply = if od { plyover.unwrap() } else { ply };
            // --plysum LO:HI:ADD (networks agent 2026-11-21): ADD plies more on boards with a tile sum in [LO, HI), for depth aimed at build steps
            let ply = match plysum { Some((lo, hi, ad)) if sum >= lo && sum < hi => { psn.fetch_add(1, Relaxed); ply + ad }, _ => ply };
            aswin = 0; asin = false;
            let ply = match aftershock { Some((lo, hi, n, ad)) => { let tight = count_empty(b) == 0 && (0..4).any(|d| t.mv(b, d).0 != b) && pairs_of(b) <= 1;
                if tight && !asp { asl = Some(moves); } asp = tight;
                if sum >= lo && sum < hi && asl.map_or(false, |m| moves - m < n) { asn.fetch_add(1, Relaxed); aswin = ad; asin = true; ply + ad } else { ply } }, None => ply };
            let s_base = &s; let s = match (&s_as, asin) { (Some(sa), true) => sa, _ => &s };
            let (s, ply) = match (&tend, &s_end) { (Some((ts, tp, _)), Some(se)) if sum >= *ts => { ten.fetch_add(1, Relaxed); (se, (*tp).max(ply)) }, _ => (s, ply) };
            let s = match (&cfull, &s_cf) { (Some((cs, ce, _)), Some(sc)) if sum >= *cs && (count_empty(b) as u32) <= *ce && cdgate.map_or(true, |k| count_empty(b) as u32 <= k + ply.saturating_sub(1)) => { cfn.fetch_add(1, Relaxed); sc }, _ => s };
            let mut ply = ply;
            if let Some((fl, ml, fs, mx, fh, frel)) = tfreeze { let near = frel > 0 && (2u64 << max_exp(b)).saturating_sub(sum) <= frel;
                let m = if sum >= fs && sum < fh && !near { chain_mask(b, fl, ml, mx) } else { 0 };
                if m != 0 { tfn.fetch_add(1, Relaxed); ply += tfplus; }
                let rmin = std::env::var("G2048_TECHFZR").ok().map_or(1u32 << (fl + 1), |v| v.parse().unwrap());
                g2048::search::FREEZE.with(|f| f.set(if m == 0 { (0, 0) } else { (m, rmin) })); }
            // a board of a frame with a stored policy: the stored move, played on the oriented board
            let mut pm: Option<(u64, u32)> = None; let mut mflag = false;
            let mut fum = false;   // --cornerum: the move came from a --umask table
            let mut ffr = false;   // --frm: the move came from a frame
            let (mut ufz, mut uch, mut urh, mut uli) = (false, false, false, 9u8);   // --srclog
            let mut ulz = false;   // --umloose changed the move
            let mut skp = false;   // --slotkeep changed the move
            let mut evt = false;   // G2048_ENVUM vetoed the envelope's move
            let mut dvt = false;   // G2048_DEATHVETO changed the move
            // --envpol: the stored move of the exact solve, before every frame and before the search (eh: the board is in the table)
            // --envlast: the frames first, the table only on boards that no frame holds
            let infr = envlast && !am.fr && anyframe(b);
            // --layoff LO:HI (networks agent 2026-11-20): with a tile sum in [LO, HI) the envelope table, the masked tables and the frames are skipped, so the search plays
            let loff = layoff.map_or(false, |(lo, hi)| sum >= lo && sum < hi) || laychain.map_or(false, |(cm, ct)| {
                let cnt = |v: u64| (0..16).filter(|&i| (b >> (4 * i)) & 15 == v).count(); let m = max_exp(b) as u64;
                let mut v = m; while v > 1 && cnt(v) == 1 { v -= 1; } m == cm && v + 1 == ct }); if loff { lofn.fetch_add(1, Relaxed); }
            let mut tbhit = false;
            let mut f12h = false;
            if let Some((fs, hi)) = &f12 { if sum >= 30742 && sum < *hi && { let mut v: Vec<u64> = (0..16).map(|i| (b >> (4 * i)) & 15).collect(); v.sort_unstable_by(|x, y| y.cmp(x)); v[0] == 14 && v[1] == 13 && v[2] == 12 && v[3] == 11 && v[4] < 11 } {
                f12n[0].fetch_add(1, Relaxed);
                let mk = |x: u64| { let mut m = x; for i in 0..16 { if (x >> (4 * i)) & 15 >= 11 { m |= 15 << (4 * i); } } m };
                let key = |x: u64| { let m = mk(x); (0..8).map(|s| g2048::blkt::fsym(m, s)).min().unwrap() };
                let mb = mk(b); let (mut k, mut s0) = (mb, 0usize); for s9 in 1..8 { let y = g2048::blkt::fsym(mb, s9); if y < k { k = y; s0 = s9; } }
                if let Some(r) = fs.sc[0].get(k) { let m = (r * 15.0).round() as u32; f12n[1].fetch_add(1, Relaxed);
                    let lk: Vec<(usize, u64)> = (0..4).filter_map(|d| { let y = t.mv(b, d).0; if y == b { None } else { Some((d, key(y))) } }).collect();
                    let mut ks: Vec<u64> = lk.iter().map(|x| x.1).collect(); ks.sort_unstable(); ks.dedup();
                    let al: Vec<usize> = lk.iter().filter(|(_, y)| ks.iter().position(|z| z == y).map_or(false, |r| m >> r & 1 == 1)).map(|x| x.0).collect();
                    if f12dump { println!("f12 {:016x} {:016x} {}", b, k, al.iter().fold(0u32, |a, &d| a | 1 << d)); }
                    let d = al.first().copied();
                    if let Some(d) = d { let (z, r) = t.mv(b, d); pm = Some((z, r)); fum = true; ufz = true; uli = 7; f12h = true; f12n[2].fetch_add(1, Relaxed); } } } }
            if let Some((lo, hi, nf)) = tbfirst { if pm.is_none() && !loff && !am.fr && sum >= lo && sum < hi { for (tb, f, lowf) in tbs.iter().take(nf) { if let Some((p, b2, ts)) = tb.norm(b) {
                if let Some(lf) = lowf { if tb.low_at(lf, p, b2) { continue; } }
                let d2 = tb.pol_at(f, p, b2); let a2 = t.mv(b2, d2).0;
                if a2 != b2 { for d in 0..4 { let (z, r) = t.mv(b, d); if z != b && (if ts == 0 { z } else { tb.apply(ts, z) }) == a2 { pm = Some((z, r)); tm += 1; tbhit = true; tbfn.fetch_add(1, Relaxed); break; } } }
                break; } } } }
            let msadv = |ms: &g2048::chainstore::ChainStore, b: u64| -> (bool, Option<[bool; 4]>) { let (mut k, mut s0) = (b, 0usize);
                for s in 1..8 { let x = g2048::blkt::fsym(b, s); if x < k { k = x; s0 = s; } }
                let Some(r) = ms.sc[0].get(k) else { return (false, None) }; let m = (r * 15.0).round() as u32; let (mut out, mut any) = ([false; 4], false);
                for d2 in 0..4 { if m >> d2 & 1 == 0 { continue; } let ta = t.mv(k, d2).0; if ta == k { continue; }
                    for d in 0..4 { let y = t.mv(b, d).0; if y != b && g2048::blkt::fsym(y, s0) == ta { out[d] = true; any = true; } } }
                (true, if any { Some(out) } else { None }) };
            let uadv = |li: usize, um: &g2048::blku::UMask| -> Option<[bool; 4]> { if blist == Some(li) && !blive { return None; } match mstore.iter().position(|x| x.1 == li) { Some(j) => { let (held, sa) = msadv(&mstore[j].0, b);
                    if !mscheck { if msmiss && !held { if let Some(m) = um.advise(b, |d| t.mv(b, d).0) {
                        let mm = (0..4).fold(0u32, |a, d| a | ((m[d] as u32) << d)); msmc.set(msmc.get() | ((1 | mm << 1) << (5 * j))); } } return sa; } let ua = um.advise(b, |d| t.mv(b, d).0);
                    let k = match (sa, ua) { (Some(x), Some(y)) => if x == y { 0 } else { 1 }, (Some(_), None) => 2, (None, Some(_)) => if held { 4 } else { 3 }, (None, None) => 5 }; msc[j][k].fetch_add(1, Relaxed);
                    if msmiss && k == 3 { let m = ua.unwrap(); let mut kk = b; for s in 1..8 { let x = g2048::blkt::fsym(b, s); if x < kk { kk = x; } }
                        println!("msmiss {} {} {} {:016x} {:016x} {}", mstore[j].1, g, moves, b, kk, (0..4).fold(0u32, |a, d| a | ((m[d] as u32) << d))); }
                    if msdump && ua.is_some() { let mut kk = b; for s in 1..8 { let x = g2048::blkt::fsym(b, s); if x < kk { kk = x; } }
                        let km = um.advise(kk, |d| t.mv(kk, d).0).map_or(0u32, |m| (0..4).fold(0, |a, d| a | ((m[d] as u32) << d))); if km != 0 { println!("msdump {:016x} {}", kk, km); } }
                    ua }
                None => { let ua = um.advise(b, |d| t.mv(b, d).0); match &umalt { Some((i, alt, md)) if *i == li => { let xa = alt.advise(b, |d| t.mv(b, d).0);
                    let wide = match (ua, xa) { (Some(l), Some(x)) => (0..4).all(|d| !l[d] || x[d]), _ => false };
                    match md { 0 => if wide { xa } else { ua }, 1 => if wide { ua } else { xa }, _ => xa } }, _ => ua } } } };
            let eh = if infr || loff || tbhit || f12h || am.env { false } else { match envmove(b, sum) { Some(d) => {
                let veto = envum && { evn.fetch_add(1, Relaxed); umasks.iter().enumerate().filter(|(li, _)| am.um >> li & 1 == 0).find_map(|(li, um)| uadv(li, um).map(|m| (li, m))).map_or(false, |(li, m)| !m[d] && (envumt.is_empty() || envumt.contains(&li))) };
                if veto { evt = true; evx.fetch_add(1, Relaxed); false } else {
                let (z, r) = t.mv(b, d); assert!(z != b, "--envpol: the stored move is illegal on its board"); pm = Some((z, r)); true } }, None => false } };
            if envpol.is_some() && !eh { eleft = true; }
            if pm.is_none() && blkfirst { if let Some(bm) = &blkmask { if let Some(adv) = (if !blkchain || chainok(b, bm.x.g, bm.x.n_blocks()) { bm.advise(b, |d| t.mv(b, d).0) } else { None }) {
                let sc = s.scores(b, ply); let (mut bd, mut bs, mut nd, mut ns) = (4usize, f32::MIN, 4usize, f32::MIN);
                for d in 0..4 { if let Some(q) = sc[d] { if q > ns { ns = q; nd = d; } if adv[d] && q > bs { bs = q; bd = d; } } }
                if bd < 4 { let (z, r) = t.mv(b, bd); pm = Some((z, r)); bkm.fetch_add(1, Relaxed); if nd != bd { bkd.fetch_add(1, Relaxed); } } } } }
            let mut cschk: Option<(usize, bool)> = None; let mut cschm: Option<[bool; 4]> = None;
            let umadv = if pm.is_none() && !loff { match &chainstore {
                None => umasks.iter().enumerate().filter(|(li, _)| am.um >> li & 1 == 0).find_map(|(li, um)| uadv(li, um).map(|x| (li, x))),
                Some((cs, ci, lo, hi)) => { let ci = *ci;
                    let ask = |from: usize| umasks.iter().enumerate().skip(from).filter(|(li, _)| am.um >> li & 1 == 0).find_map(|(li, um)| uadv(li, um).map(|x| (li, x)));
                    let pre = umasks.iter().enumerate().take(ci).filter(|(li, _)| am.um >> li & 1 == 0).find_map(|(li, um)| uadv(li, um).map(|x| (li, x)));
                    if pre.is_some() || sum < *lo || sum > *hi { pre.or_else(|| ask(ci)) } else if csmask { csc[0].fetch_add(1, Relaxed);
                        let held = cs.held(b, 0); let (mut sm, mut lg): (Option<[bool; 4]>, [bool; 4]) = (None, [false; 4]); let (mut vv, mut fv) = ([-1f32; 4], [1f64; 4]);
                        if held { csc[1].fetch_add(1, Relaxed); let (q, fw) = cs.moves2x(csfringe.as_ref(), b, 0, |x, d| t.mv(x, d).0); let e = if csalone { cseps.expect("G2048_CSALONE needs G2048_CSEPS") } else { cseps.unwrap_or(umasks[ci].eps) };
                            let mut v = [q[0] as f32, q[1] as f32, q[2] as f32, q[3] as f32];
                            if csmode == 3 { for x in v.iter_mut() { if *x >= 0.0 { *x = ((*x * 65535.0 + 0.5) as u16) as f32 * (1.0 / 65535.0); } } } vv = v; fv = fw; let mut best = 0f32; for d in 0..4 { if v[d] > best { best = v[d]; } }
                            let mut m = [false; 4]; let mut kp = false; for d in 0..4 { if v[d] >= 0.0 { lg[d] = true; if v[d] >= best - e { m[d] = true; } else if csmode == 2 && fw[d] < 1.0 - 1e-9 { m[d] = true; kp = true; } } }
                            if kp && best > umasks[ci].t.vmin { csm[8].fetch_add(1, Relaxed); }
                            if best > (if csalone { 0.0 } else { umasks[ci].t.vmin }) && m != lg { sm = Some(m); csc[2].fetch_add(1, Relaxed); } }
                        if cscheck { let rest = ask(ci); let ua = rest.filter(|x| x.0 == ci).map(|x| x.1);
                            let k = match (held, sm, ua) { (true, Some(m), Some(u)) => if m == u { 0 } else { 1 }, (true, None, Some(_)) => 2, (true, Some(_), None) => 3, (true, None, None) => 4, (false, _, Some(_)) => 5, (false, _, None) => 6 };
                            csm[k].fetch_add(1, Relaxed); if held { cschm = Some(sm.unwrap_or(lg)); }
                            if csdump && k <= 3 && k != 0 { println!("csmdump {} {} {:016x} k {} store {:?} uni8q {:?} v {:?} fw {:?}", g, moves, b, k, sm, ua, vv, fv); } rest }
                        else if held { match sm { Some(m) => { csc[9].fetch_add(1, Relaxed); Some((ci, m)) }, None => { csc[10].fetch_add(1, Relaxed); ask(if csalone { ci } else { ci + 1 }) } } }
                        else { ask(ci) } } else { csc[0].fetch_add(1, Relaxed);
                        let mut ans: Option<(usize, bool, [f64; 4])> = None;
                        if cs.held(b, 0) { csc[1].fetch_add(1, Relaxed); let (q, f) = cs.moves2x(csfringe.as_ref(), b, 0, |x, d| t.mv(x, d).0); let mut bd = 4usize;
                            for d in 0..4 { if q[d] >= 0.0 && (bd == 4 || q[d] > q[bd]) { bd = d; } }
                            if bd < 4 && q[bd] > 0.0 { let full = (0..4).all(|d| f[d] >= 1.0 - 1e-9); csc[2].fetch_add(1, Relaxed); if full { csc[3].fetch_add(1, Relaxed); } ans = Some((bd, full, q)); } }
                        let rest = if cscheck || ans.is_none() { ask(ci) } else { None };
                        if let (Some((bd, full, q)), Some((li, adv))) = (ans, rest) { if li == ci { csc[11].fetch_add(1, Relaxed); let al = adv[bd];
                            if al { csc[4].fetch_add(1, Relaxed); if full { csc[5].fetch_add(1, Relaxed); } }
                            if full && !al { let qa = (0..4).filter(|&d| adv[d] && q[d] >= 0.0).map(|d| q[d]).fold(f64::MIN, f64::max); if qa > f64::MIN { csc[8].fetch_add(((q[bd] - qa).max(0.0) * 1e9) as u64, Relaxed); } }
                            if csdump && !al { println!("csdump {} {} {:016x} {} {} q {:.6} {:.6} {:.6} {:.6}", g, moves, b, (0..4).fold(0, |m, d| m | ((adv[d] as u32) << d)), bd, q[0], q[1], q[2], q[3]); } } }
                        if cscheck { cschk = ans.map(|x| (x.0, x.1)); rest }
                        else if let Some((d, _, _)) = ans { let (z, r) = t.mv(b, d); pm = Some((z, r)); fum = true; uli = ci as u8; csc[9].fetch_add(1, Relaxed); None }
                        else { csc[10].fetch_add(1, Relaxed); rest } } } } } else { None };
            if let Some((li, adv)) = umadv {
                // G2048_UMFORCED=1 (architecture agent, 2026-11-21): when the mask allows exactly one legal move, that move is played
                // without the search, whose scores would choose nothing (off with --umm, G2048_UMMFIRST, --cornerout, --cornerum, umdump, --losses and --tabcmp, which read them)
                let forced = if umforced && umm.is_none() && !ummfirst && !cornerout && !cornerum && !umdump && !losses && !tabcmp { let al: Vec<usize> = (0..4).filter(|&d| adv[d] && t.mv(b, d).0 != b).collect(); if al.len() == 1 { Some(al[0]) } else { None } } else { None };
                if let Some(fd) = forced { let mut fd = fd;
                    if let Some((lo, hi, e, m)) = umloose { if sum >= lo && sum < hi && count_empty(b) <= e { ulzn.fetch_add(1, Relaxed);
                        let sc = s.scores(b, ply); let qf = sc[fd].unwrap_or(f32::MIN); let (mut nd, mut ns) = (fd, qf);
                        for d in 0..4 { if let Some(q) = sc[d] { if q > ns { ns = q; nd = d; } } }
                        if nd != fd && ns - qf > m { fd = nd; ulz = true; ulzc.fetch_add(1, Relaxed); } } }
                    if let Some((lo, hi)) = slotkeep { if Some(li) == sk8 && !ulz && sum >= lo && sum < hi && slot_of(b) && !slot_of(t.mv(b, fd).0) { skn.fetch_add(1, Relaxed);
                        if let Some(m6) = umasks[sk6.unwrap()].advise(b, |d| t.mv(b, d).0) {
                            let ks: Vec<usize> = (0..4).filter(|&d| m6[d] && t.mv(b, d).0 != b && slot_of(t.mv(b, d).0)).collect();
                            if !ks.is_empty() { let nd = if ks.len() == 1 { ks[0] } else { let sc = s.scores(b, ply); let mut nd = ks[0]; for &d in &ks { if sc[d].unwrap_or(f32::MIN) > sc[nd].unwrap_or(f32::MIN) { nd = d; } } nd };
                                if sklog { println!("slotkeep {} {} {:016x} {} {}", g, moves, b, fd, nd); }
                                fd = nd; skp = true; skc.fetch_add(1, Relaxed); } } } }
                    if let Some(pv) = deathveto { if !ulz && !skp && (sum as u32) < dvhi { let pf = pdie(t.mv(b, fd).0); if pf >= pv {
                        let ks: Vec<usize> = (0..4).filter(|&d| d != fd && t.mv(b, d).0 != b && pdie(t.mv(b, d).0) == 0.0).collect(); dvn.fetch_add(1, Relaxed);
                        if !ks.is_empty() { let nd = if ks.len() == 1 { ks[0] } else { let sc = s.scores(b, ply); let mut nd = ks[0]; for &d in &ks { if sc[d].unwrap_or(f32::MIN) > sc[nd].unwrap_or(f32::MIN) { nd = d; } } nd };
                            if dvlog { println!("deathveto {} {} {:016x} {} {} {} {:.3}", g, moves, b, li, fd, nd, pf); }
                            fd = nd; dvt = true; dvc.fetch_add(1, Relaxed); } } } }
                    let (z, r) = t.mv(b, fd); pm = Some((z, r)); fum = true; ufz = true; uli = li as u8; ucnt[li].0.fetch_add(1, Relaxed); umfc.fetch_add(1, Relaxed); } else {
                // G2048_UMPLY=K (architecture agent, ported 2026-11-22 05:40 from N/luck_umf4, a play change): the masked tables' search runs at
                // min(K, ply) plies; G2048_UMPLYB=LO:HI only on boards with a tile sum in [LO, HI); G2048_UMPLYNA=2, 3 or 23 only with that many
                // allowed legal moves. The block tables' site (blkfirst) is left at full depth, as in the tests on the frozen conf.
                let una = (0..4).filter(|&d| adv[d] && t.mv(b, d).0 != b).count();
                let uok = umplyb.map_or(true, |(lo, hi)| sum >= lo && sum < hi) && umplyna.as_ref().map_or(true, |v| v.contains(&una));
                let sc = s.scores(b, if uok { umply.map_or(ply, |k| k.min(ply)) } else { ply }); let (mut bd, mut bs, mut nd, mut ns) = (4usize, f32::MIN, 4usize, f32::MIN);
                for d in 0..4 { if let Some(q) = sc[d] { if q > ns { ns = q; nd = d; } if adv[d] && q > bs { bs = q; bd = d; } } }
                if umdump && bd < 4 && nd < 4 && nd != bd { println!("umdump {} {} {:016x} {} {} {} {} {}", g, moves, b, sum, bd, nd, bs, ns); }
                if let Some(m) = umm { if (!ummfirst || moves == 0) && bd < 4 && nd < 4 && ns - bs > m { bd = nd; ummc.fetch_add(1, Relaxed); } }   // --umm M: the search overrules the table when its best move scores M more than the best allowed one
                if losses { let na = (0..4).filter(|&d| adv[d] && sc[d].is_some()).count(); alw[li].0.fetch_add(1, Relaxed); if na >= 2 { alw[li].1.fetch_add(1, Relaxed); mflag = true; } if nd != bd { alw[li].2.fetch_add(1, Relaxed); } }
                // --tabcmp: on a board where an exact table gives its allowed moves and the small tables' best move differs from the network's
                // first move, which of the two is allowed (by table and by band of tile sum under and from 26880)
                if tabcmp { if let Some((tp, _, tiles, pcut, tmin)) = &tabp { if sum >= *tmin { if let Some((td, _)) = tp.best(b, *tiles, *pcut) { if nd < 4 && td != nd { let k = li * 2 + if sum < 26880 { 0 } else { 1 };
                    cmpn[k].0.fetch_add(1, Relaxed); if adv[td] { cmpn[k].1.fetch_add(1, Relaxed); } if adv[nd] { cmpn[k].2.fetch_add(1, Relaxed); } } else if nd < 4 { let k = li * 2 + if sum < 26880 { 0 } else { 1 }; cmpn[k].3.fetch_add(1, Relaxed); if adv[nd] { cmpn[k].4.fetch_add(1, Relaxed); } } } } } }
                if bd < 4 { let (z, r) = t.mv(b, bd); pm = Some((z, r)); fum = true; uli = li as u8; ucnt[li].0.fetch_add(1, Relaxed); if nd != bd { uch = true; ucnt[li].1.fetch_add(1, Relaxed); } } } }
            if pm.is_none() && !loff && !urels2.is_empty() && g2048::blku::tile_sum(b) >= urelmin && topok(b) { if let Some(b3) = g2048::blku::rel2(b) { if let Some((li, adv)) = urels2.iter().enumerate().filter(|(li, _)| am.ur2 >> li & 1 == 0).find_map(|(li, um)| um.advise(b3, |d| t.mv(b3, d).0).map(|x| (li, x))) {
                let sc = s.scores(b, ply); let (mut bd, mut bs, mut nd, mut ns) = (4usize, f32::MIN, 4usize, f32::MIN);
                for d in 0..4 { if let Some(q) = sc[d] { if q > ns { ns = q; nd = d; } if adv[d] && q > bs { bs = q; bd = d; } } }
                if bd < 4 { let (z, r) = t.mv(b, bd); pm = Some((z, r)); urcnt2[li].0.fetch_add(1, Relaxed); if nd != bd { urcnt2[li].1.fetch_add(1, Relaxed); } } } } }
            if pm.is_none() && !loff && !urels.is_empty() && g2048::blku::tile_sum(b) >= urelmin && topok(b) { if let Some(b3) = g2048::blku::rel3(b) { if let Some((li, adv)) = urels.iter().enumerate().filter(|(li, _)| am.ur >> li & 1 == 0).find_map(|(li, um)| um.advise(b3, |d| t.mv(b3, d).0).map(|x| (li, x))) {
                let sc = s.scores(b, ply); let (mut bd, mut bs, mut nd, mut ns) = (4usize, f32::MIN, 4usize, f32::MIN);
                for d in 0..4 { if let Some(q) = sc[d] { if q > ns { ns = q; nd = d; } if adv[d] && q > bs { bs = q; bd = d; } } }
                if reldump && bd < 4 { println!("reldump {} {} {:016x} {} {} {}", g, moves, b, (0..4).fold(0, |m, d| m | ((adv[d] as u32) << d)), bd, nd); }
                if bd < 4 { let (z, r) = t.mv(b, bd); pm = Some((z, r)); urh = true; urcnt[li].0.fetch_add(1, Relaxed); if nd != bd { urcnt[li].1.fetch_add(1, Relaxed); } } } } }
            if pm.is_none() { if let Some((li, adv)) = labmasks.iter().enumerate().find_map(|(li, lm)| lm.advise(b, |d| t.mv(b, d).0).map(|x| (li, x))) {
                let sc = s.scores(b, ply); let (mut bd, mut bs, mut nd, mut ns) = (4usize, f32::MIN, 4usize, f32::MIN);
                for d in 0..4 { if let Some(q) = sc[d] { if q > ns { ns = q; nd = d; } if adv[d] && q > bs { bs = q; bd = d; } } }
                if bd < 4 { let (z, r) = t.mv(b, bd); pm = Some((z, r)); bkm.fetch_add(1, Relaxed); labcnt[li].0.fetch_add(1, Relaxed); if nd != bd { bkd.fetch_add(1, Relaxed); labcnt[li].1.fetch_add(1, Relaxed); } } } }
            if pm.is_none() && !blkfirst { if let Some(bm) = &blkmask { if let Some(adv) = (if !blkchain || chainok(b, bm.x.g, bm.x.n_blocks()) { bm.advise(b, |d| t.mv(b, d).0) } else { None }) {
                let sc = s.scores(b, ply); let (mut bd, mut bs, mut nd, mut ns) = (4usize, f32::MIN, 4usize, f32::MIN);
                for d in 0..4 { if let Some(q) = sc[d] { if q > ns { ns = q; nd = d; } if adv[d] && q > bs { bs = q; bd = d; } } }
                if bd < 4 { let (z, r) = t.mv(b, bd); pm = Some((z, r)); bkm.fetch_add(1, Relaxed); if nd != bd { bkd.fetch_add(1, Relaxed); } } } } }
            if !eh && !f12h && !spols.is_empty() { if let Some((y, ea, eb)) = frame(b) { let key = (y & 0xFFFF) | ea << 16 | eb << 20;
                if let Some((_, sp)) = spols.iter().find(|p| p.0 == key) { if let Some(d) = sp.lookup_at(y, ea, eb) { let (z, r) = t.mv(y, d); if z != y { pm = Some((z, r)); tm += 1; } } } } }
            let fks: Vec<usize> = match &fix { Some(fx) if !tbrel => { let mut v = Vec::new(); fx.frames(b, &mut v); v.into_iter().map(|k| k as usize).collect() }, _ => (0..tbs.len()).collect() };
            if pm.is_none() && !loff && !am.fr && !(od && overskip) { for &fk in &fks { let (tb, f, lowf) = &tbs[fk]; if let Some((p, b2, ts)) = tb.norm(b) {
                if let Some(lf) = lowf { if tb.low_at(lf, p, b2) { continue; } }
                let d2 = tb.pol_at(f, p, b2); let a2 = t.mv(b2, d2).0;
                // --tbx: a stored move that leaves every frame is not played, the search decides that move
                let skip = tbx && !am.tbx && !anyframe(a2);
                if a2 != b2 && !skip { for d in 0..4 { let (z, r) = t.mv(b, d); if z != b && (if ts == 0 { z } else { tb.apply(ts, z) }) == a2 { pm = Some((z, r)); tm += 1; ffr = true; break; } } }
                break; }
                // --tbrel: the same frame read through a relabelling of its fixed tiles. The stored direction is read
                // on the relabelled board and played on the turned real board.
                if tbrel { if let Some((pr, b2, look, ts)) = tb.norm_rel(b) {
                    if (0..16).filter(|&i| (tb.cmask[pr] >> (4 * i)) & 15 != 0).map(|i| (b2 >> (4 * i)) & 15).min().unwrap() < tbrelmin { continue; }
                    if let Some(lf) = lowf { if tb.low_at(lf, pr, look) { continue; } }
                    let d2 = tb.pol_at(f, pr, look); let a2 = t.mv(b2, d2).0;
                    if a2 != b2 { for d in 0..4 { let (z, r) = t.mv(b, d); if z != b && (if ts == 0 { z } else { tb.apply(ts, z) }) == a2 { pm = Some((z, r)); tm += 1; relm.fetch_add(1, Relaxed); break; } } }
                    break; } } } }
            if pm.is_none() { if let Some((geo, f, eps, lam, _, _)) = rxs.iter().find(|r| to_blocks(b, r.0.g, r.0.k).map_or(false, |bb| (!r.4 || !r.0.home(bb)) && (r.5 >= 2.0 || r.0.lookup(&r.1, bb) < r.5))) { {
                let mut rv = [None; 4]; let big = |x: u64| (0..16).filter(|i| ((x >> (4 * i)) & 15) as usize >= geo.g).count();
                for d in 0..4 { let (z, _) = t.mv(b, d); if z == b { continue; }
                    rv[d] = Some(if big(z) != geo.k { geo.goal_value(geo.mv(to_blocks(b, geo.g, geo.k).unwrap(), d).0) as f64 } else { let zb = to_blocks(z, geo.g, geo.k).unwrap(); let (mut sm, mut ne) = (0f64, 0);
                        for i in 0..16 { if (zb >> (4 * i)) & 15 == 0 { ne += 1; sm += 0.9 * geo.lookup(f, zb | 1 << (4 * i)) as f64 + 0.1 * geo.lookup(f, zb | 2 << (4 * i)) as f64; } }
                        sm / ne as f64 }); }
                let best = rv.iter().flatten().cloned().fold(f64::MIN, f64::max);
                if best > f64::MIN { let sc = s.scores(b, ply); let (mut bd, mut bs, mut nd, mut ns) = (4, f32::MIN, 4, f32::MIN);
                    for d in 0..4 { if let (Some(v), Some(q)) = (rv[d], sc[d]) { if q > ns { ns = q; nd = d; } let w = q + *lam * v as f32; if v >= best - *eps && w > bs { bs = w; bd = d; } } }
                    if bd < 4 { let (z, r) = t.mv(b, bd); pm = Some((z, r)); if nd != bd { tm += 1; } } } } } }
            // --dg: the search chooses on the board with its highest gap closed. The same directions are legal on both boards
            // --frm M / --envm M (networks agent 2026-11-21): the search overrules a frame's or the envelope's move when its best move scores M more
            if pm.is_some() && ((ffr && frm.is_some()) || (eh && envm.is_some())) { let mg = if ffr { frm.unwrap() } else { envm.unwrap() };
                let sc = s.scores(b, ply); let pz = pm.unwrap().0; let (mut nd, mut ns, mut qp) = (4usize, f32::MIN, f32::MIN);
                for d in 0..4 { if let Some(q) = sc[d] { if q > ns { ns = q; nd = d; } if t.mv(b, d).0 == pz { qp = q; } } }
                if nd < 4 && qp > f32::MIN && ns - qp > mg { let (z, r) = t.mv(b, nd); pm = Some((z, r)); if ffr { frmc.fetch_add(1, Relaxed); } else { envmc.fetch_add(1, Relaxed); } } }
            // --cornerout (networks agent 2026-11-21, techniques agent A's finding): when a layer (envelope, table, frame) chose the move,
            // the largest tile (2^14 or more) sits in a corner, the search's best move takes it off the corner and the layer's move keeps it
            // there, the search's move is played
            if (cornerout || (cornerum && fum)) && pm.is_some() && max_exp(b) >= 14 { let me = max_exp(b) as u64;
                let corner = |x: u64| [0usize, 3, 12, 15].iter().any(|&i| (x >> (4 * i)) & 15 == me);
                if corner(b) && corner(pm.unwrap().0) { let sc = s.scores(b, ply); let qb = sc.iter().flatten().cloned().fold(f32::MIN, f32::max);
                    if let Some(d) = (0..4).find(|&d| sc[d] == Some(qb)) { let (z, r) = t.mv(b, d);
                        con.fetch_add(1, Relaxed); if !corner(z) { coc.fetch_add(1, Relaxed); if codump { println!("codump {:016x} {:016x} {:016x}", b, pm.unwrap().0, z); } pm = Some((z, r)); } } } }
            if !eh && (pm.is_none() || dgover) { if let Some(ds) = dg { if sum >= ds && (!dgjam || g2048::net::overdue(b)) { let bd = g2048::net::gapdown(b); if bd != b {
                if let Some((xd, _, _, _)) = s.choose_v(bd, ply) {
                    let d = (0..4).find(|&d| t.mv(bd, d).0 == xd).unwrap(); let (z, r) = t.mv(b, d);
                    assert!(z != b, "a move chosen on the board with its gap closed does not move the real board");
                    pm = Some((z, r)); dgm.fetch_add(1, Relaxed); } } } } }
            // --combo N [--cwhen E] [--cmargin M]: the combination proposer (hybrid of the technique book and the network). On a
            // board with at most E empty cells where no table answered, every legal move is also valued along its best line of
            // up to N moves in which each further move merges something, with the new tiles averaged at every step and the
            // network's ordinary value at the end of the line (or where the line stops). With no merging continuation the
            // number is the ordinary search value. The move of the best line is played if it beats the search by M points.
            if pm.is_none() && combo > 0 && count_empty(b) as usize <= cwhen { if let Some((_, _, d0, q0)) = s.choose_v(b, ply) {
                let (mut bestv, mut bestd) = (q0, d0);
                for d in 0..4 { let (a0, r0) = t.mv(b, d); if a0 == b { continue; }
                    let v = r0 as f32 + cline(&s, &t, a0, combo - 1, ply, ply.saturating_sub(2), cleaf);
                    if v > bestv + cmargin { bestv = v; bestd = d; } }
                cmt.fetch_add(1, Relaxed);
                if bestd != d0 { let (z, r) = t.mv(b, bestd); pm = Some((z, r)); cmb.fetch_add(1, Relaxed); if clog.is_some() { clogv.lock().unwrap().push((g, b, d0, bestd, q0, bestv, 99)); } } } }
            if pm.is_none() && !lines.is_empty() && count_empty(b) as usize <= lwhen { if let Some((_, _, d0, q0)) = s.choose_v(b, ply) {
                let mut val = [f32::MIN; 4]; let mut who = [usize::MAX; 4]; val[d0] = q0;
                for (pi, seq) in lines.iter() { let (a0, r0) = t.mv(b, seq[0]); if a0 == b { continue; }
                    let v = r0 as f32 + pline(&s, &t, a0, &seq[1..], ply, ply.saturating_sub(2), cleaf);
                    if v > val[seq[0]] { val[seq[0]] = v; who[seq[0]] = *pi; } }
                lnt.fetch_add(1, Relaxed);
                let bestd = (0..4).filter(|&d| d != d0).max_by(|&x, &y| val[x].partial_cmp(&val[y]).unwrap()).unwrap();
                if val[bestd] > val[d0] + lmargin { let (z, r) = t.mv(b, bestd); pm = Some((z, r)); lcnt[who[bestd]].fetch_add(1, Relaxed);
                    if clog.is_some() { clogv.lock().unwrap().push((g, b, d0, bestd, val[d0], val[bestd], who[bestd])); } } } }
            // --survive N [--seps X] [--survall]: the blunder check of the technique book (src/survive.rs). The exact probability of
            // being alive after the next N new tiles is computed for every legal move; a move more than X under the best is a
            // blunder and is taken out of the search's choice. Without --survall only on boards where the search decides (no
            // table, frame or proposer answered); with it also when a table or a frame chose a blunder (the search then picks
            // among the moves that are not blunders).
            // --sgap Y: only the moves whose search score is within Y points of the search's best take part (the others are never
            // played by the check and do not set the best survival): the check then breaks close calls and cannot give up the formation.
            if let Some((tp, margin, tiles, pcut, tmin)) = &tabp { tabm.fetch_add(1, Relaxed); if pm.is_none() && *margin >= 0.0 && sum >= *tmin { let sc = s.scores(b, ply);
                let (mut d1, mut q1) = (4usize, f32::MIN); for d in 0..4 { if let Some(q) = sc[d] { if q > q1 { q1 = q; d1 = d; } } }
                if d1 < 4 && (0..4).any(|d| d != d1 && sc[d].map_or(false, |q| q1 - q < *margin)) { tabn.fetch_add(1, Relaxed); let t1 = std::time::Instant::now();
                    if let Some((td, _)) = tp.best(b, *tiles, *pcut) { if td != d1 && sc[td].map_or(false, |q| q1 - q < *margin) { let (z, r) = t.mv(b, td); pm = Some((z, r)); tabc.fetch_add(1, Relaxed); } }
                    tabns.fetch_add(t1.elapsed().as_nanos() as u64, Relaxed); } } }
            if tabplay { if let Some((tp, _, tiles, pcut, _)) = &tabp { let k = TB.iter().rposition(|&x| sum >= x).unwrap(); tbn[k].0.fetch_add(1, Relaxed);
                if pm.is_some() { tbn[k].1.fetch_add(1, Relaxed); } else if sum >= tabfrom && sum < tabto { if let Some((td, _)) = tp.best(b, *tiles, *pcut) { let (z, r) = t.mv(b, td); pm = Some((z, r)); tabpn.fetch_add(1, Relaxed); } } } }
            if survn > 0 && (pm.is_none() || survall) && count_empty(b) as u32 <= survemp { let mut sv = if skeep { keep_of_moves(&t, b, survn) } else { g2048::survive::survival_of_moves(&t, b, survn) };
                if let Some(y) = sgap { let sc = s.scores(b, ply); let qb = sc.iter().flatten().cloned().fold(f32::MIN, f32::max);
                    let cur: Option<usize> = match pm { Some((z, _)) => (0..4).find(|&d| t.mv(b, d).0 == z), None => None };
                    for d in 0..4 { if Some(d) != cur && sc[d].map_or(true, |q| q < qb - y) { sv[d] = None; } } }
                let best = sv.iter().flatten().cloned().fold(0f32, f32::max); survt.fetch_add(1, Relaxed);
                if sv.iter().flatten().any(|&v| v < best - seps) { survb.fetch_add(1, Relaxed);
                    let cur: Option<usize> = match pm { Some((z, _)) => (0..4).find(|&d| t.mv(b, d).0 == z), None => s.choose_v(b, ply).map(|e| e.2) };
                    if let Some(nd) = cur { if sv[nd].map_or(false, |v| v < best - seps) {
                        let sc = s.scores(b, ply); let (mut bd, mut bs) = (4usize, f32::MIN);
                        for d in 0..4 { if let (Some(q), Some(v)) = (sc[d], sv[d]) { if v >= best - seps && q > bs { bs = q; bd = d; } } }
                        if bd < 4 { let (z, r) = t.mv(b, bd); survc[pm.is_some() as usize].fetch_add(1, Relaxed); pm = Some((z, r));
                            if slog.is_some() { slogv.lock().unwrap().push((g, moves, b, nd, bd, sv)); } } } } } }
            if pm.is_none() { if let Some((lo, hi, mg)) = tprep { let dist = (2u64 << max_exp(b)).saturating_sub(sum); if dist > lo && dist <= hi {
                let sc = s.scores(b, ply); let qb = sc.iter().flatten().cloned().fold(f32::MIN, f32::max);
                let (mut bd, mut be, mut bq, mut nd) = (4usize, 0u32, f32::MIN, 4usize);
                for d in 0..4 { if let Some(q) = sc[d] { if q == qb && nd == 4 { nd = d; } if q >= qb - mg { let e = count_empty(t.mv(b, d).0) as u32; if e > be || (e == be && q > bq) { bd = d; be = e; bq = q; } } } }
                if bd < 4 { tpn.fetch_add(1, Relaxed); if bd != nd { tpc.fetch_add(1, Relaxed); let (z, r) = t.mv(b, bd); pm = Some((z, r)); } } } } }
            if blkstat && sum >= 16384 && sum < 32768 { let k = ((sum - 16384) / 2048) as usize; blkc[k].fetch_add(1, Relaxed); if g2048::search::block4(b) { blkc[8 + k].fetch_add(1, Relaxed); } }
            if pm.is_none() { if let Some((lo, hi)) = form { if sum >= lo && sum < hi {
                let sc = s.scores(b, ply); let qb = sc.iter().flatten().cloned().fold(f32::MIN, f32::max);
                let (mut bd, mut bq, mut nd) = (4usize, f32::MIN, 4usize);
                for d in 0..4 { if let Some(q) = sc[d] { if q == qb && nd == 4 { nd = d; } if q > bq && g2048::search::block4(t.mv(b, d).0) { bd = d; bq = q; } } }
                fmn.fetch_add(1, Relaxed); if bd < 4 { fmk.fetch_add(1, Relaxed); if bd != nd { fmc.fetch_add(1, Relaxed); let (z, r) = t.mv(b, bd); pm = Some((z, r)); } } } } }
            if pm.is_none() { if let Some((lo, hi, mg)) = tsteer { let dist = (2u64 << max_exp(b)).saturating_sub(sum); if dist > lo && dist <= hi {
                let sc = s.scores(b, ply); let qb = sc.iter().flatten().cloned().fold(f32::MIN, f32::max);
                let (mut bd, mut bk, mut bq, mut nd) = (4usize, 0u32, f32::MIN, 4usize);
                for d in 0..4 { if let Some(q) = sc[d] { if q == qb && nd == 4 { nd = d; } if q >= qb - mg { let k = steer_key(t.mv(b, d).0).min(2); if bd == 4 || k > bk || (k == bk && q > bq) { bd = d; bk = k; bq = q; } } } }
                if bd < 4 { tsn.fetch_add(1, Relaxed); if bd != nd { tsc.fetch_add(1, Relaxed); let (z, r) = t.mv(b, bd); pm = Some((z, r)); } } } } }
            if pm.is_none() { if let Some((lo, hi, mg, me)) = tcorner { if sum >= lo && sum < hi && max_exp(b) >= me {
                let sc = s.scores(b, ply); let qb = sc.iter().flatten().cloned().fold(f32::MIN, f32::max);
                let (mut bd, mut bk, mut bq, mut nd) = (4usize, false, f32::MIN, 4usize);
                for d in 0..4 { if let Some(q) = sc[d] { if q == qb && nd == 4 { nd = d; } if q >= qb - mg { let k = in_corner(t.mv(b, d).0); if bd == 4 || (k && !bk) || (k == bk && q > bq) { bd = d; bk = k; bq = q; } } } }
                if bd < 4 { tcn.fetch_add(1, Relaxed); if bd != nd { tcc.fetch_add(1, Relaxed); let (z, r) = t.mv(b, bd); pm = Some((z, r)); } } } } }
            if pm.is_none() { if let Some((lo, hi, mg)) = tfeed { if sum >= lo && sum < hi {
                let sc = s.scores(b, ply); let qb = sc.iter().flatten().cloned().fold(f32::MIN, f32::max);
                let (mut bd, mut bk, mut bq, mut nd) = (4usize, 0u32, f32::MIN, 4usize);
                for d in 0..4 { if let Some(q) = sc[d] { if q == qb && nd == 4 { nd = d; } if q >= qb - mg { let k = g2048::search::far_empty(t.mv(b, d).0); if bd == 4 || k > bk || (k == bk && q > bq) { bd = d; bk = k; bq = q; } } } }
                if bd < 4 { tfdn.fetch_add(1, Relaxed); if bd != nd { tfdc.fetch_add(1, Relaxed); let (z, r) = t.mv(b, bd); pm = Some((z, r)); } } } } }
            if pm.is_none() { if let Some((lo, hi, fr)) = tblock { if sum >= lo && sum < hi {
                let sc = s.scores(b, ply); let qb = sc.iter().flatten().cloned().fold(f32::MIN, f32::max); let mg = fr * qb.abs();
                let (mut bd, mut bq, mut nd) = (4usize, f32::MIN, 4usize);
                for d in 0..4 { if let Some(q) = sc[d] { if q == qb && nd == 4 { nd = d; } if q >= qb - mg && q > bq && g2048::search::block4f(t.mv(b, d).0) { bd = d; bq = q; } } }
                tbkn.fetch_add(1, Relaxed); tbkq.fetch_add(qb.max(0.0) as u64, Relaxed);
                if bd < 4 { tbke.fetch_add(1, Relaxed); if bd != nd { tbkc.fetch_add(1, Relaxed); let (z, r) = t.mv(b, bd); pm = Some((z, r)); } } } } }
            if pm.is_none() { if let Some((lo, hi)) = tkeep { if sum >= lo && sum < hi {
                let sc = s.scores(b, ply); let qb = sc.iter().flatten().cloned().fold(f32::MIN, f32::max);
                let (mut bd, mut bq, mut nd) = (4usize, f32::MIN, 4usize);
                for d in 0..4 { if let Some(q) = sc[d] { if q == qb && nd == 4 { nd = d; } if q > bq && keeps(t.mv(b, d).0) { bd = d; bq = q; } } }
                tkn.fetch_add(1, Relaxed); if bd == 4 { tkz.fetch_add(1, Relaxed); } else if bd != nd { tkc.fetch_add(1, Relaxed); let (z, r) = t.mv(b, bd); pm = Some((z, r)); } } } }
            if pm.is_none() { if let Some((lo, hi, fr, cap)) = topen { if sum >= lo && sum < hi {
                let sc = s.scores(b, ply); let qb = sc.iter().flatten().cloned().fold(f32::MIN, f32::max); let mg = fr * qb.abs();
                let (mut bd, mut bk, mut bq, mut nd) = (4usize, u32::MAX, f32::MIN, 4usize);
                for d in 0..4 { if let Some(q) = sc[d] { if q == qb && nd == 4 { nd = d; } if q >= qb - mg { let k = bdist(t.mv(b, d).0, cap); if k < bk || (k == bk && q > bq) { bd = d; bk = k; bq = q; } } } }
                if bd < 4 { topn.fetch_add(1, Relaxed); if bd != nd { topc.fetch_add(1, Relaxed); let (z, r) = t.mv(b, bd); pm = Some((z, r)); } } } } }
            lastk[(moves % 50) as usize] = pm.is_some() as u8; lastm[(moves % 50) as usize] = mflag as u8;
            let (mut x, mut rr, mut q) = match pm { Some((z, r)) => (z, r, f32::NAN), None => { let Some((x, rr, _, q)) = s.choose_v(b, ply) else {
                if let Some(bi) = blist { if moves == 0 { let m = umasks[bi].advise(b, |d| t.mv(b, d).0).map_or(0u32, |m| (0..4).fold(0, |a, d| a | ((m[d] as u32) << d)));
                    println!("blist {} {:016x} 9 {} 0 10 9", g, b, m); } }
                break }; (x, rr, q) } };
            // --aftershock diagnostic (play unchanged): on a window board decided by the search, the move at the usual depth is computed too
            if asin && pm.is_none() { ascn[0].fetch_add(1, Relaxed); if let Some((x0, _, _, _)) = s_base.choose_v(b, ply.saturating_sub(aswin)) { if x0 != x { ascn[1].fetch_add(1, Relaxed); } } }
            let mut shd = false;
            if let Some((ss, sk, se)) = shield { if sum >= ss { let afs: Vec<(u64, u32)> = (0..4).map(|d| t.mv(b, d)).filter(|m| m.0 != b).collect();
                if afs.len() >= 2 && afs.iter().any(|m| count_empty(m.0) <= sk) { shn.fetch_add(1, Relaxed);
                    let mut memo = std::collections::HashMap::new(); let ds: Vec<f64> = afs.iter().map(|m| 1.0 - shield_surv(&t, m.0, sk, &mut memo)).collect();
                    let dmin = ds.iter().cloned().fold(1.0f64, f64::min);
                    if let Some(ix) = afs.iter().position(|m| m.0 == x) { if ds[ix] > dmin + se {
                        let sc = s.scores(b, ply); let (mut bz, mut br, mut bq) = (0u64, 0u32, f32::MIN);
                        for d in 0..4 { let (z, r) = t.mv(b, d); if z == b { continue; } let Some(j) = afs.iter().position(|m| m.0 == z) else { continue };
                            if ds[j] <= dmin + se { let qd = sc[d].unwrap_or(f32::MIN / 2.0); if bz == 0 || qd > bq { bz = z; br = r; bq = qd; } } }
                        if bz != 0 { x = bz; rr = br; q = f32::NAN; shd = true; shc.fetch_add(1, Relaxed); } } } } } }
            let mut tbd = false;
            if let Some((tm, tmg, tlo, thi, tn, te)) = tiebreak { if pm.is_none() && !shd && sum >= tlo && sum < thi {
                let sx: Option<f32> = if tm == 0 { if cutoff_flag(x) { Some(0.0) } else { None } }
                    else if tm == 2 { let px = head_after(x); if px * 1000.0 >= tn as f32 { Some(1.0 - px) } else { None } }
                    else if count_empty(x) <= te { let v = g2048::survive::survival(&t, x, tn); if v < 1.0 { Some(v) } else { None } } else { None };
                if let Some(sx) = sx { tbrn.fetch_add(1, Relaxed); let sc = s.scores(b, ply); let qb = sc.iter().flatten().cloned().fold(f32::MIN, f32::max);
                    let (mut bz, mut br, mut bs, mut bq) = (0u64, 0u32, sx, f32::MIN);
                    for d in 0..4 { let Some(qd) = sc[d] else { continue }; if qb - qd >= tmg { continue; } let (z, r) = t.mv(b, d); if z == b || z == x { continue; }
                        let sz = if tm == 0 { if cutoff_flag(z) { 0.0 } else { 1.0 } } else if tm == 2 { 1.0 - head_after(z) } else { g2048::survive::survival(&t, z, tn) };
                        if tm == 2 && sz < sx + te as f32 / 1000.0 { continue; }
                        if sz > bs + 1e-6 || (bz != 0 && (sz - bs).abs() <= 1e-6 && qd > bq) { bz = z; br = r; bs = sz; bq = qd; } }
                    if bz != 0 { x = bz; rr = br; q = f32::NAN; tbd = true; tbrc.fetch_add(1, Relaxed); } } } }
            let mut dva = false;
            if dvall && (sum as u32) < dvhi { if let Some(pv) = deathveto { let pf = pdie(x); if pf >= pv {
                let ks: Vec<usize> = (0..4).filter(|&d| t.mv(b, d).0 != b && t.mv(b, d).0 != x && pdie(t.mv(b, d).0) == 0.0).collect(); dan.fetch_add(1, Relaxed);
                if !ks.is_empty() { let sc = s.scores(b, ply); let mut nd = ks[0]; for &d in &ks { if sc[d].unwrap_or(f32::MIN) > sc[nd].unwrap_or(f32::MIN) { nd = d; } }
                    if dvlog { println!("deathvetoall {} {} {:016x} {} {:.3}", g, moves, b, nd, pf); }
                    let (z, r) = t.mv(b, nd); x = z; rr = r; q = f32::NAN; dva = true; dac.fetch_add(1, Relaxed); } } } }
            let mut tgv = false;
            if let Some(fr) = tailguard { if let Some((p, tl)) = snake(b) { if tl + 1 < 16 {
                let nib = |y: u64, i: usize| (y >> (4 * i)) & 15; let fc = p[tl + 1];
                let expose = |y: u64| nib(b, fc) != 0 && nib(y, fc) == 0 && nib(y, p[tl]) == nib(b, p[tl]);
                if expose(x) { tgn.fetch_add(1, Relaxed); let sc = s.scores(b, ply); let qb = sc.iter().flatten().cloned().fold(f32::MIN, f32::max); let mg = fr * qb.abs(); let px = pdie(x);
                    let mut nd = 4usize; for d in 0..4 { let (z, _) = t.mv(b, d); if z == b || z == x || expose(z) || snake(z).is_none() || pdie(z) > px { continue; }
                        let Some(qd) = sc[d] else { continue }; if qd < qb - mg { continue; } if nd == 4 || qd > sc[nd].unwrap_or(f32::MIN) { nd = d; } }
                    if nd < 4 { if dvlog { println!("tailguard {} {} {:016x} {} {}", g, moves, b, nd, tl); } let (z, r) = t.mv(b, nd); x = z; rr = r; q = f32::NAN; tgv = true; tgc.fetch_add(1, Relaxed); } } } } }
            let mut s3v = false;
            if let Some(gap) = s3veto { if (sum as u32) < dvhi && count_empty(x) <= 2 {
                let sv = g2048::survive::survival_of_moves(&t, b, 2); let best = sv.iter().flatten().cloned().fold(0f32, f32::max);
                let sx = g2048::survive::survival(&t, x, 2); s3n.fetch_add(1, Relaxed);
                if best - sx >= gap { let sc = s.scores(b, ply); let mut nd = 4usize;
                    for d in 0..4 { if let Some(v) = sv[d] { if v >= best - 0.02 && t.mv(b, d).0 != x && (nd == 4 || sc[d].unwrap_or(f32::MIN) > sc[nd].unwrap_or(f32::MIN)) { nd = d; } } }
                    if nd < 4 { let c0: u8 = if shd { 8 } else if tbd { 10 } else if ulz { 9 } else if skp { 11 } else if evt { 12 } else if dvt { 13 } else if dva { 14 } else if pm.is_none() { 0 } else if eh { 6 } else if ffr { 5 } else if fum { if ufz { 1 } else if uch { 2 } else { 3 } } else if urh { 4 } else { 7 };
                        if dvlog { println!("s3veto {} {} {:016x} {} {} {} {:.4} {:.4} {:.3}", g, moves, b, nd, c0, uli, sx, best, pdie(x)); }
                        let (z, r) = t.mv(b, nd); x = z; rr = r; q = f32::NAN; s3v = true; s3c.fetch_add(1, Relaxed); } } } }
            if let Some(m) = cschm { if (0..4).any(|d| m[d] && t.mv(b, d).0 == x) { csm[7].fetch_add(1, Relaxed); } }
            if let Some((d, full)) = cschk { if t.mv(b, d).0 == x { csc[6].fetch_add(1, Relaxed); if full { csc[7].fetch_add(1, Relaxed); } } }   // G2048_CSCHECK: the store's move against the move played
            if srclog.is_some() { let c: u8 = if shd { 8 } else if tbd { 10 } else if ulz { 9 } else if skp { 11 } else if evt { 12 } else if dvt { 13 } else if dva { 14 } else if s3v { 15 } else if tgv { 16 } else if pm.is_none() { 0 } else if eh { 6 } else if ffr { 5 } else if fum { if ufz { 1 } else if uch { 2 } else { 3 } } else if urh { 4 } else { 7 };
                srclogv.lock().unwrap().push((g, moves, b, x, c, uli)); }
            if let Some((rn, rk, rz, wb, rall)) = rollout { if !eh && (rall || g2048::net::overdue(b)) {
                // the fast player of the rollouts: the first frame that holds the board, else a 1-ply search
                let fast = |y: u64| -> Option<(u64, u32)> {
                    for (tb, f, lowf) in &tbs { if let Some((p, b2, ts)) = tb.norm(y) {
                        if let Some(lf) = lowf { if tb.low_at(lf, p, b2) { continue; } }
                        let d2 = tb.pol_at(f, p, b2); let a2 = t.mv(b2, d2).0;
                        if a2 != b2 { for d in 0..4 { let (z, r) = t.mv(y, d); if z != y && (if ts == 0 { z } else { tb.apply(ts, z) }) == a2 { return Some((z, r)); } } }
                        break; } }
                    s.choose_v(y, 1).map(|(z, r, _, _)| (z, r)) };
                let mvs: Vec<(u64, u32)> = (0..4).map(|d| t.mv(b, d)).filter(|m| m.0 != b).collect();
                if mvs.len() >= 2 { rob.fetch_add(1, Relaxed);
                    let i0 = mvs.iter().position(|m| m.0 == x).unwrap();
                    let mut ret = vec![vec![0f64; rn]; mvs.len()];
                    for (mi, &(a, r0)) in mvs.iter().enumerate() { for k in 0..rn {
                        let mut rg = Rng(seed ^ (g + 1).wrapping_mul(0x9E3779B97F4A7C15) ^ (moves + 1).wrapping_mul(0xC2B2AE3D27D4EB4F) ^ (k as u64 + 1).wrapping_mul(0x165667B19E3779F9));
                        let mut y = spawn(a, &mut rg); let mut tot = r0 as f64; let mut n = 0u32; let mut alive = true;
                        loop {
                            if max_exp(y) >= 15 { tot += wb; alive = false; break; }
                            if rk > 0 && n >= rk { break; }
                            let Some((z, r)) = fast(y) else { alive = false; break };
                            tot += r as f64; n += 1; y = spawn(z, &mut rg); }
                        if alive { tot += s.state_v(y, 1, 0).unwrap_or(0.0) as f64; }
                        ret[mi][k] = tot; } }
                    let (mut best, mut bz) = (i0, rz);
                    for mi in 0..mvs.len() { if mi == i0 { continue; }
                        let d: Vec<f64> = (0..rn).map(|k| ret[mi][k] - ret[i0][k]).collect(); let m = d.iter().sum::<f64>() / rn as f64;
                        let v = d.iter().map(|e| (e - m) * (e - m)).sum::<f64>() / (rn as f64 - 1.0); let se = (v / rn as f64).sqrt();
                        if m > 0.0 && se > 0.0 && m / se > bz { bz = m / se; best = mi; } }
                    if best != i0 { x = mvs[best].0; rr = mvs[best].1; q = f32::NAN; rod.fetch_add(1, Relaxed); } } } }
            if msmiss && !mscheck { let c = msmc.get(); if c != 0 { msmc.set(0); for j in 0..mstore.len() { let e = (c >> (5 * j)) & 31; if e & 1 == 0 { continue; }
                let m = e >> 1; let ins = (0..4).any(|d| m >> d & 1 == 1 && t.mv(b, d).0 == x);
                println!("msplay {} {} {} {} {:016x} {} {}", mstore[j].1, g, moves, tsum(b), b, m, ins as u8); } } }
            if let Some(bi) = blist { if moves == 0 {
                let m = umasks[bi].advise(b, |d| t.mv(b, d).0).map_or(0u32, |m| (0..4).fold(0, |a, d| a | ((m[d] as u32) << d)));
                let d = (0..4).find(|&d| t.mv(b, d).0 == x).unwrap_or(9); let ins = d < 4 && m >> d & 1 == 1;
                let c: u8 = if shd { 8 } else if tbd { 10 } else if ulz { 9 } else if skp { 11 } else if evt { 12 } else if dvt { 13 } else if dva { 14 } else if s3v { 15 } else if tgv { 16 } else if pm.is_none() { 0 } else if eh { 6 } else if ffr { 5 } else if fum { if ufz { 1 } else if uch { 2 } else { 3 } } else if urh { 4 } else { 7 };
                println!("blist {} {:016x} {} {} {} {} {}", g, b, d, m, ins as u8, c, uli); }
                break; }
            if let Some((_, li)) = &u6log { let um = &umasks[*li]; if um.t.locate(b).is_some() {
                let m = um.advise(b, |d| t.mv(b, d).0).map_or(0u8, |m| (0..4).fold(0u8, |a, d| a | ((m[d] as u8) << d)));
                let d = (0..4).find(|&d| t.mv(b, d).0 == x).unwrap_or(9) as u8;
                let c: u8 = if shd { 8 } else if tbd { 10 } else if ulz { 9 } else if skp { 11 } else if evt { 12 } else if dvt { 13 } else if dva { 14 } else if s3v { 15 } else if tgv { 16 } else if pm.is_none() { 0 } else if eh { 6 } else if ffr { 5 } else if fum { if ufz { 1 } else if uch { 2 } else { 3 } } else if urh { 4 } else { 7 };
                u6r.extend_from_slice(&b.to_le_bytes()); u6r.extend_from_slice(&[m, d, c, uli]); u6r.extend_from_slice(&(g as u32).to_le_bytes()); } }
            if trace.is_some() { tr.push(b); if tracex { tr.push(x); } }
            score += rr as u64; moves += 1; if eh { em += 1; } else { eo += 1; }
            // E[u] over the spawn: the search value of x (PLY >= 2), or one chance layer over the 1-ply values (PLY = 1)
            // With pruning (cprob > 0) a value depends on the path that first computed it, and with a squeeze table the
            // value of an afterstate inside the table is not the mean of the searched values of its boards. So the mean
            // is taken here over the same numbers the luck uses: every spawn is valued before the spawn is drawn.
            if explicit { s.prepare_after(x, ply.saturating_sub(2)); }
            let (eu, u) = if explicit {
                let ne = count_empty(x) as f64; let (mut eu, mut vals) = (0.0f64, [(0u64, 0.0f64); 32]); let mut n = 0;
                for i in 0..16 {
                    if (x >> (4 * i)) & 0xF != 0 { continue; }
                    for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] {
                        let sb = x | (tile << (4 * i));
                        let v = s.state_vp(sb, ply, ply.saturating_sub(2), (p / ne) as f32).unwrap_or(0.0) as f64;   // p stays the search's pruning weight, so play is unchanged
                        let pw = if tile == 2 { p4luck } else { 1.0 - p4luck };   // the luck's weight is the game's own law, P(4) = 6554/65536 (Lean agent, 2026-11-21)
                        eu += pw / ne * v; vals[n] = (sb, v); n += 1;
                    }
                }
                b = sp(x, &mut rng);
                (eu, vals[..n].iter().find(|e| e.0 == b).unwrap().1)
            } else {
                let eu = if ply >= 2 { (q - rr as f32) as f64 } else { s.after_v(x, ply, 1) as f64 };
                b = sp(x, &mut rng);
                (eu, s.state_v(b, ply, ply.saturating_sub(2)).unwrap_or(0.0) as f64)
            };
            let band = ((tsum(x) >> 10) as usize).min(NB - 1);
            la[band] += u - eu;
            // --luck2: the second luck column (in place of the relative luck) is the luck of the new tile read with another
            // network at 1-ply: w(board) = max over the moves of reward + value, 1e6 for an afterstate with a 32768 (a network
            // of the win objective). Any function of the board gives a luck of mean zero, so the estimate stays unbiased.
            if let Some(n2) = &net2 {
                // every afterstate of every new tile goes through the second network in one batch with prefetch (Net::v_batch gives
                // the same f32 as Net::v); the maxima and the sum are taken in the order of the one-board-at-a-time code this
                // replaces (runs/speed_apply_luck2batch.py)
                let ne = count_empty(x) as f64; let mut e2 = 0f64;
                let mut zs: Vec<u64> = Vec::with_capacity(128); let mut mvs: Vec<(u32, u32, u32)> = Vec::with_capacity(128); let mut ys: Vec<(u64, f64)> = Vec::with_capacity(32);
                for i in 0..16 { if (x >> (4 * i)) & 0xF != 0 { continue; } for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] { let y = x | (tile << (4 * i));
                    for d in 0..4 { let (z, r) = t.mv(y, d); if z == y { continue; } if max_exp(z) >= 15 { mvs.push((ys.len() as u32, r, u32::MAX)); } else { mvs.push((ys.len() as u32, r, zs.len() as u32)); zs.push(z); } }
                    ys.push((y, p)); } }
                let mut zv = vec![0f32; zs.len()]; let mut zi: Vec<u32> = Vec::new(); n2.v_batch(&zs, &mut zv, &mut zi);
                let mut wy = vec![f64::MIN; ys.len()];
                for &(k, r, q) in &mvs { let v = r as f64 + if q == u32::MAX { 1e6 } else { zv[q as usize] as f64 }; if v > wy[k as usize] { wy[k as usize] = v; } }
                let mut wb = 0f64;
                for (k, &(y, p)) in ys.iter().enumerate() { let w = if wy[k] == f64::MIN { 0.0 } else { wy[k] }; let pw = if p < 0.5 { p4luck } else { 1.0 - p4luck }; e2 += pw / ne * w; if y == b { wb = w; } }
                lr[band] += wb - e2; }
            else if eu > 1.0 { lr[band] += u / eu - 1.0; }
        }
        if tm > 0 { tgames.fetch_add(1, Relaxed); tmoves.fetch_add(tm, Relaxed); }
        if envpol.is_some() { ec[0].fetch_add(em, Relaxed); ec[1].fetch_add(eo, Relaxed); ec[2].fetch_add(eleft as u64, Relaxed); ec[3].fetch_add((eleft && won) as u64, Relaxed); ec[4].fetch_add((eo > 0) as u64, Relaxed); }
        let e14 = match (&ggeo, won) {
            (Some(geo), true) => (0..16).filter(|&i| ((b >> (4 * i)) & 15) as usize == geo.g).any(|tc| {
                let mut m = 0u64; for i in 0..16 { let e = ((b >> (4 * i)) & 15) as usize; m |= (if i == tc { geo.g as u64 } else if e >= geo.g { 15 } else { e as u64 }) << (4 * i); }
                geo.clean(m) }),
            (Some(_), false) => false,
            _ => max_exp(b) >= 14 };
        leafn.fetch_add(g2048::search::LEAVES.with(|l| l.get()) - leaves0, Relaxed);
        let w = wins.fetch_add(won as u64, Relaxed) + won as u64; let k = done.fetch_add(1, Relaxed) + 1;
        if k % step == 0 && k < games { eprintln!("progress {k}/{games} games | 32768 {:.2}% so far ({w} wins) | {:.0} s", 100.0 * w as f64 / k as f64, t0.elapsed().as_secs_f64()); }
        if trace.is_some() && tracex { tr.push(b); }
        if let Some((f, _)) = &u6log { if !u6r.is_empty() { use std::io::Write; f.lock().unwrap().write_all(&u6r).unwrap(); } }
        // --losses: for every lost game the tile sum of its last board and how many of its last 50 moves a layer chose (the search chose the others)
        if losses && !won { lossv.lock().unwrap().push((tsum(b), lastk.iter().map(|&x| x as u32).sum::<u32>().min(moves as u32), moves.min(50) as u32, lastm.iter().map(|&x| x as u32).sum::<u32>())); }
        (won, e14, moves, score, la, lr, arrived, tsum(b), tr)
    });
    if let Some(f) = &trace { let v: Vec<u8> = r.iter().flat_map(|x| x.8.iter().cloned().chain(std::iter::once(0u64))).flat_map(|b| b.to_le_bytes()).collect(); std::fs::write(f, &v).unwrap(); }
    if let Some((ds, f)) = &dump {
        let v: Vec<u8> = r.iter().filter_map(|x| x.6).flat_map(|b| b.to_le_bytes()).collect();
        std::fs::write(f, &v).unwrap();
        std::fs::write(format!("{f}.idx"), r.iter().enumerate().filter(|(_, x)| x.6.is_some()).map(|(i, _)| format!("{}\n", i as u64 + first)).collect::<String>()).unwrap();
        println!("luck | {} | ply {} | {} of {games} games arrive at a tile sum of {ds}, boards in {f}", a[1], a[5], v.len() / 8);
    }
    if rollout.is_some() { println!("luck | --rollout: {:.1} boards per game with rollouts, the move changed on {:.2}% of them", rob.load(Relaxed) as f64 / games as f64, 100.0 * rod.load(Relaxed) as f64 / rob.load(Relaxed).max(1) as f64); }
    if tbrel { println!("luck | --tbrel: {:.1} moves per game read through a relabelled frame", relm.load(Relaxed) as f64 / games as f64); }
    if dg.is_some() { println!("luck | --dg: {:.1} moves per game chosen on the board with its gap closed", dgm.load(Relaxed) as f64 / games as f64); }
    if !tbs.is_empty() { let tg = tgames.load(Relaxed); println!("luck | frame tables: {:.1}% of the games use one, {:.1} table moves per such game", 100.0 * tg as f64 / games as f64, tmoves.load(Relaxed) as f64 / tg.max(1) as f64); }
    if !rxs.is_empty() { let tg = tgames.load(Relaxed); println!("luck | blocks table: it overrules the network in {:.1}% of the games, {:.1} times per such game", 100.0 * tg as f64 / games as f64, tmoves.load(Relaxed) as f64 / tg.max(1) as f64); }
    if !spols.is_empty() { let tg = tgames.load(Relaxed); println!("luck | score-mode tables: {:.1}% of the games use one, {:.1} table moves per such game", 100.0 * tg as f64 / games as f64, tmoves.load(Relaxed) as f64 / tg.max(1) as f64); }
    if let Some(f) = &clog { let mut v = clogv.lock().unwrap(); v.sort_by_key(|x| x.0); std::fs::write(f, v.iter().map(|x| format!("{} {:016x} {} {} {:.1} {:.1} {}\n", x.0, x.1, x.2, x.3, x.4, x.5, x.6)).collect::<String>()).unwrap(); }
    if let Some(f) = &srclog { let mut v = srclogv.lock().unwrap(); v.sort(); std::fs::write(f, v.iter().map(|x| format!("{} {} {:016x} {:016x} {} {}\n", x.0, x.1, x.2, x.3, x.4, x.5)).collect::<String>()).unwrap(); }
    if let Some(f) = &dlog { let mut v = dlogv.lock().unwrap(); v.sort(); std::fs::write(f, v.iter().map(|x| format!("{} {} {:016x} {} {}\n", x.0, x.1, x.2, x.3, x.4)).collect::<String>()).unwrap(); }
    if plygap.is_some() { println!("luck | --plygap: {:.1} boards per game searched deeper for a close call{}", gapn.load(Relaxed) as f64 / games as f64,
        if plyiter { (4..9).map(|p| format!(" | to {}-ply {:.1}", p, itern[p].load(Relaxed) as f64 / games as f64)).collect::<String>() } else { String::new() }); }
    if survn > 0 { println!("luck | --survive {} --seps {}: asked on {:.1} boards per game, a blunder among the legal moves on {:.2}, the search's choice replaced on {:.3}, a table or frame move replaced on {:.3}", survn, seps,
        survt.load(Relaxed) as f64 / games as f64, survb.load(Relaxed) as f64 / games as f64, survc[0].load(Relaxed) as f64 / games as f64, survc[1].load(Relaxed) as f64 / games as f64); }
    if let Some(f) = &slog { let mut v = slogv.lock().unwrap(); v.sort_by(|x, y| (x.0, x.1).cmp(&(y.0, y.1))); std::fs::write(f, v.iter().map(|x| format!("{} {} {:016x} {} {} {}\n", x.0, x.1, x.2, x.3, x.4, x.5.iter().map(|e| e.map_or("nan".to_string(), |v| format!("{:.4}", v))).collect::<Vec<_>>().join(" "))).collect::<String>()).unwrap(); }
    println!("luck | network values computed on the CPU: {:.0} per game", leafn.load(Relaxed) as f64 / games as f64);
    if tfreeze.is_some() { println!("luck | --tfreeze: the chain frozen on {:.1} boards per game", tfn.load(Relaxed) as f64 / games as f64); }
    if blkstat { println!("luck | --blockstat: share of boards to move with the corner block, by tile sum from 16384 in steps of 2048: {}", (0..8).map(|k| { let (n, y) = (blkc[k].load(Relaxed), blkc[8 + k].load(Relaxed)); format!("{:.0}%", 100.0 * y as f64 / n.max(1) as f64) }).collect::<Vec<_>>().join(" ")); }
    if let Some((lo, hi, ad)) = plysum { println!("luck | --plysum {lo}:{hi}:{ad}: {:.1} boards per game searched {ad} plies deeper", psn.load(Relaxed) as f64 / games as f64); }
    if umm.is_some() || frm.is_some() || envm.is_some() { println!("luck | margins --umm {:?} --frm {:?} --envm {:?}: per game the search overruled {:.2} table, {:.2} frame and {:.2} envelope moves", umm, frm, envm, ummc.load(Relaxed) as f64 / games as f64, frmc.load(Relaxed) as f64 / games as f64, envmc.load(Relaxed) as f64 / games as f64); }
    if cornerout || cornerum { println!("luck | --cornerout/--cornerum: {:.1} layer moves per game checked with the largest tile in a corner, {:.2} per game replaced by the search move that leaves the corner", con.load(Relaxed) as f64 / games as f64, coc.load(Relaxed) as f64 / games as f64); }
    if let Some((cm, ct)) = laychain { println!("luck | --layoff chain:{cm}:{ct}: {:.1} boards per game played by the search alone (tables, frames and envelope skipped)", lofn.load(Relaxed) as f64 / games as f64); }
    if let Some((lo, hi, nf)) = tbfirst { println!("luck | --tbfirst {lo}:{hi}:{nf}: {:.1} moves per game from the first {nf} frames before the tables", tbfn.load(Relaxed) as f64 / games as f64); }
    if let Some((lo, hi)) = layoff { println!("luck | --layoff {lo}:{hi}: {:.1} boards per game played by the search alone (tables, frames and envelope skipped)", lofn.load(Relaxed) as f64 / games as f64); }
    if form.is_some() { println!("luck | --form block: {:.1} boards per game in the window, {:.1} with a block-keeping move, {:.2} per game with another move than the search", fmn.load(Relaxed) as f64 / games as f64, fmk.load(Relaxed) as f64 / games as f64, fmc.load(Relaxed) as f64 / games as f64); }
    if tkeep.is_some() { println!("luck | --tkeep: {:.1} search boards per game in the window, {:.2} per game with no keeping move, {:.2} per game with another move than the search", tkn.load(Relaxed) as f64 / games as f64, tkz.load(Relaxed) as f64 / games as f64, tkc.load(Relaxed) as f64 / games as f64); }
    if topen.is_some() { println!("luck | --topen: {:.1} search boards per game in the window, {:.2} per game with another move than the search", topn.load(Relaxed) as f64 / games as f64, topc.load(Relaxed) as f64 / games as f64); }
    if tblock.is_some() { let n = tbkn.load(Relaxed); println!("luck | --tblock: {:.1} search boards per game in the window, mean best score {:.0}, {:.2} per game with a block move within the margin, {:.2} per game with another move than the search", n as f64 / games as f64, tbkq.load(Relaxed) as f64 / n.max(1) as f64, tbke.load(Relaxed) as f64 / games as f64, tbkc.load(Relaxed) as f64 / games as f64); }
    if tfeed.is_some() { println!("luck | --tfeed: {:.1} boards per game in the window, {:.2} per game with another move than the search", tfdn.load(Relaxed) as f64 / games as f64, tfdc.load(Relaxed) as f64 / games as f64); }
    if tcorner.is_some() { println!("luck | --tcorner: {:.1} boards per game in the window, {:.2} per game with another move than the search", tcn.load(Relaxed) as f64 / games as f64, tcc.load(Relaxed) as f64 / games as f64); }
    if tsteer.is_some() { println!("luck | --tsteer: {:.1} boards per game in the window, {:.2} per game with another move than the search", tsn.load(Relaxed) as f64 / games as f64, tsc.load(Relaxed) as f64 / games as f64); }
    if tprep.is_some() { println!("luck | --tprep: {:.1} boards per game in the window, {:.2} per game with another move than the search", tpn.load(Relaxed) as f64 / games as f64, tpc.load(Relaxed) as f64 / games as f64); }
    if tend.is_some() { println!("luck | --tend: {:.1} boards per game searched by the end searcher", ten.load(Relaxed) as f64 / games as f64); }
    if aftershock.is_some() { println!("luck | --aftershock: {:.1} boards per game searched deeper, {:.2} of them decided by the search, the deeper move differs on {:.3}", asn.load(Relaxed) as f64 / games as f64, ascn[0].load(Relaxed) as f64 / games as f64, ascn[1].load(Relaxed) as f64 / games as f64); }
    if let Some(fr) = tailguard { println!("luck | G2048_TAILGUARD {fr}: {} final moves empty the feeder cell, {} changed ({:.4} a game)", tgn.load(Relaxed), tgc.load(Relaxed), tgc.load(Relaxed) as f64 / games as f64); }
    if let Some(gp) = s3veto { println!("luck | G2048_S3VETO {gp}: {} crowded final moves checked, {} changed ({:.4} a game)", s3n.load(Relaxed), s3c.load(Relaxed), s3c.load(Relaxed) as f64 / games as f64); }
    if dvall { println!("luck | G2048_DEATHVETOALL: {} final moves that die on the next spawn, {} changed to a safe move", dan.load(Relaxed), dac.load(Relaxed)); }
    if let Some(pv) = deathveto { println!("luck | G2048_DEATHVETO {pv}: {} one-move table boards whose move dies on the next spawn with p >= {pv}, {} moves changed to a safe move ({:.4} a game)", dvn.load(Relaxed), dvc.load(Relaxed), dvc.load(Relaxed) as f64 / games as f64); }
    if envum { println!("luck | G2048_ENVUM: {} envelope moves asked, {} vetoed by a masked table ({:.3} a game)", evn.load(Relaxed), evx.load(Relaxed), evx.load(Relaxed) as f64 / games as f64); }
    if let Some((lo, hi)) = slotkeep { println!("luck | --slotkeep {lo}:{hi}: {} boards where uni8q's one allowed move takes the 2048 out of its wall slot ({:.4} a game), {} moves changed to uni6x's slot-keeping move ({:.4} a game)", skn.load(Relaxed), skn.load(Relaxed) as f64 / games as f64, skc.load(Relaxed), skc.load(Relaxed) as f64 / games as f64); }
    if let Some((lo, hi, e, m)) = umloose { println!("luck | --umloose {lo}:{hi}:{e}:{m}: {:.2} one-move boards per game scored, {:.2} moves per game changed", ulzn.load(Relaxed) as f64 / games as f64, ulzc.load(Relaxed) as f64 / games as f64); }
    if let Some((ss, sk, se)) = shield { println!("luck | --shield {ss}:{sk}:{se}: {:.1} boards per game checked, {:.2} moves per game changed", shn.load(Relaxed) as f64 / games as f64, shc.load(Relaxed) as f64 / games as f64); }
    if avals.iter().any(|v| v.tiebreak.is_some()) { println!("luck | --tiebreak (all arms together): {:.2} boards per game with a flagged chosen move, {:.3} moves per game changed", tbrn.load(Relaxed) as f64 / games as f64, tbrc.load(Relaxed) as f64 / games as f64); }
    if let Some((cs, ce, cp)) = cfull { println!("luck | --cfull {cs}:{ce}:{cp}: {:.1} boards per game searched with cprob {cp}", cfn.load(Relaxed) as f64 / games as f64); }
    if !plyrec.is_empty() || !plyempty.is_empty() || plygap.is_some() { println!("luck | deeper search on {:.1} boards per game{}", deepn.load(Relaxed) as f64 / games as f64, plyrec.iter().map(|(i, n)| format!(" | {} ({}-ply) fired on {:.1}", RECN[*i], n, recn[*i].load(Relaxed) as f64 / games as f64)).collect::<String>()); }
    if losses { let v = lossv.lock().unwrap(); const LB: [u64; 9] = [0, 23552, 26880, 28928, 30720, 31744, 32256, 32640, 32768];
        println!("luck | --losses: {} lost games of {}; by tile sum of the last board: games lost there, and the share of their last 50 moves chosen by the search (the rest by a layer)", v.len(), games);
        for k in 0..9 { let (lo, hi) = (LB[k], if k == 8 { u64::MAX } else { LB[k + 1] }); let w: Vec<&(u64, u32, u32, u32)> = v.iter().filter(|x| x.0 >= lo && x.0 < hi).collect(); if w.is_empty() { continue; }
            let (l, m): (u32, u32) = (w.iter().map(|x| x.1).sum(), w.iter().map(|x| x.2).sum());
            println!("luck | --losses: from {:>5}: {:>4} games ({:.1}% of the losses) | search chose {:.1}% of their last 50 moves | games with more than half of those moves by the search: {} | an exact table allowed two or more moves on {:.1}% of their last 50 moves", lo, w.len(), 100.0 * w.len() as f64 / v.len() as f64, 100.0 * (m - l) as f64 / m.max(1) as f64, w.iter().filter(|x| 2 * (x.2 - x.1) > x.2).count(), 100.0 * w.iter().map(|x| x.3).sum::<u32>() as f64 / m.max(1) as f64); }
        for li in 0..16 { let (n, c, d) = (alw[li].0.load(Relaxed), alw[li].1.load(Relaxed), alw[li].2.load(Relaxed)); if n > 0 {
            println!("luck | --losses: exact table {}: {} boards answered; two or more moves allowed on {:.1}% of them (the search picks among them); the search's own first move was not allowed on {:.1}%", li, n, 100.0 * c as f64 / n as f64, 100.0 * d as f64 / n as f64); } } }
    if tabcmp { for k in 0..32 { let (n, c, d, e, sa) = (cmpn[k].0.load(Relaxed), cmpn[k].1.load(Relaxed), cmpn[k].2.load(Relaxed), cmpn[k].3.load(Relaxed), cmpn[k].4.load(Relaxed)); if n + e > 0 {
        println!("luck | --tabcmp: exact table {} ({} 26880), all {} boards it answers: it allows the small tables' move on {:.2}% and the network's move on {:.2}%", k / 2, if k % 2 == 0 { "under" } else { "from" }, n + e, 100.0 * (sa + c) as f64 / (n + e) as f64, 100.0 * (sa + d) as f64 / (n + e) as f64);
        println!("luck | --tabcmp: exact table {} on boards with a tile sum {} 26880: the two players' first moves differ on {} boards of {} ({:.1}%); there the table allows the small tables' move on {:.1}% and the network's move on {:.1}%", k / 2, if k % 2 == 0 { "under" } else { "from" }, n, n + e, 100.0 * n as f64 / (n + e) as f64, 100.0 * c as f64 / n.max(1) as f64, 100.0 * d as f64 / n.max(1) as f64); } } }
    if tabplay { println!("luck | --tabplay: the small tables played {:.1} moves a game (tile sums {} to {})", tabpn.load(Relaxed) as f64 / games as f64, tabfrom, if tabto == u64::MAX { "the end".to_string() } else { tabto.to_string() });
        println!("luck | --tabplay: moves by tile sum and the share a table layer answered: {}", (0..8).map(|k| { let (n, c) = (tbn[k].0.load(Relaxed), tbn[k].1.load(Relaxed));
        format!("from {}: {} moves, {:.1}%", TB[k], n, 100.0 * c as f64 / n.max(1) as f64) }).collect::<Vec<_>>().join(" | ")); }
    if tabp.is_some() && !tabplay { let (m, n, c) = (tabm.load(Relaxed) as f64, tabn.load(Relaxed) as f64, tabc.load(Relaxed) as f64);
        println!("luck | --tabask: {:.0} moves; the tables were asked on {:.2}% of them (a close call) and changed the move on {:.2}% ({:.1} a game); {:.2} ms a call, {:.1} CPU-seconds a game for the calls", m, 100.0 * n / m.max(1.0), 100.0 * c / m.max(1.0), c / games as f64, tabns.load(Relaxed) as f64 / 1e6 / n.max(1.0), tabns.load(Relaxed) as f64 / 1e9 / games as f64); }
    if !lines.is_empty() { println!("luck | --lines: asked on {} boards, changed the move of the search: {}", lnt.load(Relaxed), lnames.iter().zip(&lcnt).map(|(n, c)| format!("{} {}", n, c.load(Relaxed))).collect::<Vec<_>>().join(", ")); }
    if combo > 0 { println!("luck | --combo {}: asked on {} boards, changed the move of the search on {}", combo, cmt.load(Relaxed), cmb.load(Relaxed)); }
    for (i, c) in ucnt.iter().enumerate() { println!("luck | --umask {}: {} moves with advice, {} changed", i, c.0.load(Relaxed), c.1.load(Relaxed)); }
    for (j, (_, mi)) in mstore.iter().enumerate() { let m: Vec<u64> = msc[j].iter().map(|x| x.load(Relaxed)).collect();
        println!("luck | G2048_MSTORE table {mi}{}: both advise, the same set {}, another set {}; the store advises and the table not {}; the table advises and the board is not held {}, held without a set {}; neither {}",
            if mscheck { " (check: the table's advice played)" } else { "" }, m[0], m[1], m[2], m[3], m[4], m[5]); }
    if chainstore.is_some() && csmask { let c: Vec<u64> = csc.iter().map(|x| x.load(Relaxed)).collect(); let m: Vec<u64> = csm.iter().map(|x| x.load(Relaxed)).collect();
        println!("luck | G2048_CHAINSTORE mask{}: asked on {} boards, held {}, the store advises on {}; store sets used {}, held without advice {}", if cscheck { " (check)" } else { "" }, c[0], c[1], c[2], c[9], c[10]);
        if cscheck { println!("luck | G2048_CSMASK check: both advise, the same set {}, another set {}; held: uni8q advises and the store not {}, the store advises and uni8q not {}, neither {}; not held: uni8q advises {}, not {}; held boards where the played move is in the store's set {}; moves kept as not all held on {} boards", m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8]); } }
    else if chainstore.is_some() { let c: Vec<u64> = csc.iter().map(|x| x.load(Relaxed)).collect();
        println!("luck | G2048_CHAINSTORE{}: asked on {} boards, held {}, answered {} ({} full); where the table advises ({} answered boards) it allows the move on {} ({} of the full), value given up on full boards {:.6}; the move played on {} ({} of the full); store moves played {}, boards passed on {}",
            if cscheck { " (check: the moves of the run without the store played)" } else { "" }, c[0], c[1], c[2], c[3], c[11], c[4], c[5], c[8] as f64 * 1e-9, c[6], c[7], c[9], c[10]); }
    { let st = std::fs::read_to_string("/proc/self/status").unwrap_or_default(); let f = |k: &str| st.lines().find(|l| l.starts_with(k)).map_or(String::new(), |l| l.split_whitespace().nth(1).unwrap_or("").to_string());
      println!("luck | memory: VmHWM {} kB, VmRSS {} kB, RssAnon {} kB, RssFile {} kB", f("VmHWM:"), f("VmRSS:"), f("RssAnon:"), f("RssFile:")); }
    if f12.is_some() { println!("luck | G2048_F12: {} boards with the free12 walls, {} held by the store, {} moves played from it", f12n[0].load(Relaxed), f12n[1].load(Relaxed), f12n[2].load(Relaxed)); }
    if umforced { println!("luck | G2048_UMFORCED: {} masked-table moves played without the search (one allowed legal move); the changed counts above leave them out", umfc.load(Relaxed)); }
    for (i, c) in urcnt2.iter().enumerate() { println!("luck | --umaskrel2 {}: {} moves with advice, {} changed", i, c.0.load(Relaxed), c.1.load(Relaxed)); }
    for (i, c) in urcnt.iter().enumerate() { println!("luck | --umaskrel {}: {} moves with advice, {} changed", i, c.0.load(Relaxed), c.1.load(Relaxed)); }
    for (d, c) in labdirs.iter().zip(&labcnt) { println!("luck | --labmask {}: {} moves with advice, {} changed", d.rsplit('/').next().unwrap(), c.0.load(Relaxed), c.1.load(Relaxed)); }
    if blkmask.is_some() || !labmasks.is_empty() { println!("luck | --blkmask or --labmask: {} moves with advice from the table, {} of them changed the move of the search", bkm.load(Relaxed), bkd.load(Relaxed)); }
    if envpol.is_some() { let c: Vec<u64> = ec.iter().map(|x| x.load(Relaxed)).collect(); let wn = r.iter().filter(|x| x.0).count() as u64;
        println!("luck | --envpol: {} moves from the table, {} other moves ({:.2}% from the table) | a board to move was not in the table in {} of {games} games ({} of them with a move played outside, {} of them won) | {} games never left the table ({} of them won)",
            c[0], c[1], 100.0 * c[0] as f64 / (c[0] + c[1]).max(1) as f64, c[2], c[4], c[3], games - c[2], wn - c[3]); }
    if let Some(f) = flight { println!("luck | --gpuflight: {}", f.report()); }   // before the summary: scripts read the last line
    if let Some((_, _, lo)) = &follow { println!("luck | --follow: {:.1} moves per game replayed from A's trace under tile sum {lo}", flm.load(Relaxed) as f64 / fln.load(Relaxed).max(1) as f64); }
    let n = r.len() as f64; let w = r.iter().filter(|x| x.0).count() as f64; let p = w / n;
    println!("luck | {} | ply {}{}{} | {} | {games} games | seed {seed} | 16384 {:.2}% | 32768 {:.2}% +- {:.2} (plain count) | {:.2} s per game per core",
        a[1], a[5], if cprob > 0.0 { format!(" cprob {cprob}") } else { String::new() }, opt("--sq").map_or(String::new(), |f| format!(" with table {f}")) + &opt("--spol").map_or(String::new(), |f| format!(" with policy {f}")), opt("--pool").map_or("from an empty board".to_string(), |f| format!("from {f}")), 100.0 * r.iter().filter(|x| x.1).count() as f64 / n,
        100.0 * p, 100.0 * (p * (1.0 - p) / n).sqrt(), t0.elapsed().as_secs_f64() * g2048::fastgpu::cores() as f64 / n);
    if let Some(f) = opt("--out") {
        let line = |x: &(bool, bool, u64, u64, [f64; NB], [f64; NB], Option<u64>, u64, Vec<u64>)| -> String { let mut l = format!("{} {} {} {}", x.0 as u8, x.1 as u8, x.2, x.3);
            for v in x.4.iter().chain(x.5.iter()) { l += &format!(" {v:.6e}"); } l += &format!(" {}\n", x.7); l };
        let mut o = std::io::BufWriter::new(std::fs::File::create(&f).unwrap());
        for x in &r { o.write_all(line(x).as_bytes()).unwrap(); }
        // --arms: every arm's own lines next to OUT (OUT's stem + ".NAME.out")
        let stem = f.strip_suffix(".out").unwrap_or(&f).to_string();
        for (k, (nm, _, _)) in arms.iter().enumerate() { let mut o = std::io::BufWriter::new(std::fs::File::create(format!("{stem}.{nm}.out")).unwrap());
            for x in &r[k * games as usize..(k + 1) * games as usize] { o.write_all(line(x).as_bytes()).unwrap(); } }
    }
}
