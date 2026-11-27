// Reference for the CUT / OFF leaf predicates (Lean agent, 2026-11-23, THEORY 9.86).
// Board: u64, cell i = nibble i (row i/4, column i%4), value = exponent.
fn transpose(x: u64) -> u64 {
    let a1 = x & 0xF0F00F0FF0F00F0F; let a2 = x & 0x0000F0F00000F0F0; let a3 = x & 0x0F0F00000F0F0000;
    let a = a1 | (a2 << 12) | (a3 >> 12);
    let b1 = a & 0xFF00FF0000FF00FF; let b2 = a & 0x00FF00FF00000000; let b3 = a & 0x00000000FF00FF00;
    b1 | (b2 >> 24) | (b3 << 24)
}
fn flip_h(b: u64) -> u64 { ((b & 0x000F000F000F000F) << 12) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0xF000F000F000F000) >> 12) }
fn flip_v(b: u64) -> u64 { (b << 48) | ((b << 16) & 0x0000FFFF00000000) | ((b >> 16) & 0x00000000FFFF0000) | (b >> 48) }
fn syms(b: u64) -> [u64; 8] { let t = transpose(b); let v = flip_v(b); let tv = flip_v(t); [b, flip_h(b), v, flip_h(v), t, flip_h(t), tv, flip_h(tv)] }
const SNAKE: [usize; 16] = [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12];
const T: u8 = 6; // chain tiles are 64 and up
#[inline] fn cell(b: u64, i: usize) -> u8 { ((b >> (4 * i)) & 15) as u8 }
/// returns (off, cut, cut_occupied)
pub fn cut_off(b: u64) -> (bool, bool, bool) {
    let mx = (0..16).map(|i| cell(b, i)).max().unwrap();
    // frame: among the images with the max in cell 0, the largest key (LT, LA, o[SNAKE[1]], ..., o[SNAKE[15]])
    let mut best: Option<[u8; 17]> = None;
    for o in syms(b) {
        if cell(o, 0) != mx { continue; }
        let s: Vec<u8> = SNAKE.iter().map(|&i| cell(o, i)).collect();
        let mut lt = 1; while lt < 16 && s[lt] >= T && s[lt] < s[lt - 1] { lt += 1; }
        let mut la = 1; while la < 16 && s[la] > 0 && s[la] < s[la - 1] { la += 1; }
        let mut k = [0u8; 17]; k[0] = lt as u8; k[1] = la as u8; k[2..17].copy_from_slice(&s[1..16]);
        if best.map_or(true, |bb| k > bb) { best = Some(k); }
    }
    let k = match best { None => return (true, false, false), Some(k) => k };
    let l = k[0] as usize; if l >= 16 { return (false, false, false); }
    let end = if l == 1 { mx } else { k[l] };       // k[2..] holds s[1..], so s[l-1] = k[l]
    let slot = k[l + 1];                             // s[l]
    let need = end - 1;
    let present = (0..16).any(|i| cell(b, i) == need);
    let cut = present && slot != need;
    (false, cut, cut && slot > 0)
}
fn main() {
    use std::io::BufRead;
    let (mut n, mut bad) = (0, 0);
    for l in std::io::stdin().lock().lines() {
        let l = l.unwrap(); let p: Vec<&str> = l.split_whitespace().collect();
        let b = u64::from_str_radix(p[0], 16).unwrap();
        let want = (p[1] == "1", p[2] == "1", p[3] == "1");
        n += 1; if cut_off(b) != want { bad += 1; if bad < 5 { eprintln!("mismatch {} {:?} {:?}", p[0], cut_off(b), want); } }
    }
    println!("{} boards, {} mismatches", n, bad);
}
