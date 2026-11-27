// techniques agent A 2026-11-23: exact 9-cell sub-game under row 0 = 14 13 12 10 and row 1 = . 7 8 9.
// Cells: 0 = (1,0); 1..4 = row 2; 5..8 = row 3. Moves L, R, U; D is left out, L is illegal while (1,0) is empty
// (it would slide 7 8 9 off the chain). Goal: a 128 that merges into the 128 at (1,1).
// stdin: one state per line, 9 exponents separated by spaces. stdout: V and the value of L R U (or - if illegal).
use std::collections::HashMap;
use std::io::BufRead;
type S = [u8; 9];
fn pack(s: &S) -> u64 { s.iter().enumerate().fold(0u64, |a, (i, &x)| a | ((x as u64) << (4 * i))) }
fn line(v: &[u8]) -> Vec<u8> { let t: Vec<u8> = v.iter().cloned().filter(|&x| x > 0).collect(); let mut o = Vec::new(); let mut i = 0;
    while i < t.len() { if i + 1 < t.len() && t[i] == t[i + 1] { o.push(t[i] + 1); i += 2 } else { o.push(t[i]); i += 1 } } o.resize(v.len(), 0); o }
fn mv(s: &S, d: u8) -> Option<S> {
    let mut o = *s;
    match d {
        0 => { if s[0] == 0 { return None } for r in 0..2 { let b = 1 + 4 * r; let l = line(&s[b..b + 4]); o[b..b + 4].copy_from_slice(&l) } }
        1 => { for r in 0..2 { let b = 1 + 4 * r; let mut v: Vec<u8> = s[b..b + 4].to_vec(); v.reverse(); let mut l = line(&v); l.reverse(); o[b..b + 4].copy_from_slice(&l) } }
        _ => { let l = line(&[s[0], s[1], s[5]]); o[0] = l[0]; o[1] = l[1]; o[5] = l[2];
               for c in 1..4 { let l = line(&[s[1 + c], s[5 + c]]); o[1 + c] = l[0]; o[5 + c] = l[1] } }
    }
    if o == *s { None } else { Some(o) }
}
fn goal(s: &S) -> bool { s[0] == 7 || s[2] == 7 || (s[0] == 0 && s[1] == 7) || (s[0] == 0 && s[1] == 0 && s[5] == 7) || (s[2] == 0 && s[6] == 7) || s[3] == 8 || s[4] == 9 }
struct Sol { m: HashMap<u64, f32> }
impl Sol {
    fn v(&mut self, s: &S) -> f32 { if goal(s) { return 1.0 } let k = pack(s); if let Some(&x) = self.m.get(&k) { return x }
        let mut b = 0f32; for d in 0..3 { if let Some(a) = mv(s, d) { b = b.max(self.q(&a)) } } self.m.insert(k, b); b }
    fn q(&mut self, a: &S) -> f32 { let e: Vec<usize> = (0..9).filter(|&i| a[i] == 0).collect(); let mut t = 0f32;
        for &i in &e { for (x, p) in [(1u8, 0.9f32), (2, 0.1)] { let mut b = *a; b[i] = x; t += p * self.v(&b) } } t / e.len() as f32 }
}
fn main() {
    let mut so = Sol { m: HashMap::new() };
    for l in std::io::stdin().lock().lines() { let l = l.unwrap(); let v: Vec<u8> = l.split_whitespace().map(|x| x.parse().unwrap()).collect(); if v.len() != 9 { continue }
        let s: S = v.try_into().unwrap(); let val = so.v(&s);
        let qs: Vec<String> = (0..3).map(|d| match mv(&s, d) { Some(a) => if goal(&s) { "1".into() } else { format!("{:.5}", so.q(&a)) }, None => "-".into() }).collect();
        println!("{:.5} {}", val, qs.join(" ")); }
    eprintln!("states {}", so.m.len());
}
