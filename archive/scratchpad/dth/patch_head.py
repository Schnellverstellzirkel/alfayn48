import sys
f = '/home/amipo/workspace/Glass-of-water/g2048/src/bin/luck.rs'; s = open(f).read()
P8 = [[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15],[12,13,14,15,8,9,10,11,4,5,6,7,0,1,2,3],[3,2,1,0,7,6,5,4,11,10,9,8,15,14,13,12],[15,14,13,12,11,10,9,8,7,6,5,4,3,2,1,0],[0,4,8,12,1,5,9,13,2,6,10,14,3,7,11,15],[3,7,11,15,2,6,10,14,1,5,9,13,0,4,8,12],[12,8,4,0,13,9,5,1,14,10,6,2,15,11,7,3],[15,11,7,3,14,10,6,2,13,9,5,1,12,8,4,0]]
TUP = [[0,1,2,3],[4,5,6,7],[8,9,10,11],[12,13,14,15],[0,4,8,12],[1,5,9,13],[2,6,10,14],[3,7,11,15],[0,1,4,5],[1,2,5,6],[2,3,6,7],[4,5,8,9],[5,6,9,10],[6,7,10,11],[8,9,12,13],[9,10,13,14],[10,11,14,15]]
head = '''// Death-time head (networks agent 2026-11-26, scratchpad dth/head.py): logistic n-tuple model of "the game dies within 20 moves" on a board
// to move, fitted on the base traces without the 400 studied games. Weights from G2048_HEADW (f32: 17 tuples x 65536 on the canonical
// orientation, 17 empty-cell, 25 equal-pair and 17 sum-band weights, then the bias). head_after(x): the mean death probability over the spawns.
static HEADW: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
fn headw() -> &'static Vec<f32> { HEADW.get_or_init(|| { let p = std::env::var("G2048_HEADW").expect("--tiebreak head needs G2048_HEADW"); let d = std::fs::read(&p).unwrap();
    let v: Vec<f32> = d.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect(); assert_eq!(v.len(), 1114172, "head weights"); v }) }
const HP8: [[usize; 16]; 8] = %s;
const HTUP: [[usize; 4]; 17] = %s;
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
''' % (str(P8), str(TUP))
a = 'fn parse_tiebreak(x: &str)'; assert s.count(a) == 1; s = s.replace(a, head + a)
old = '''    let m = match p[0] { "cut" => 0u8, "surv" => 1u8, _ => panic!("--tiebreak MODE: cut or surv") };
    assert!(p.len() == if m == 0 { 4 } else { 6 }, "--tiebreak cut:M:LO:HI or surv:M:LO:HI:N:E");
    (m, p[1].parse().unwrap(), p[2].parse().unwrap(), p[3].parse().unwrap(), if m == 1 { p[4].parse().unwrap() } else { 0 }, if m == 1 { p[5].parse().unwrap() } else { 0 }) }'''
new = '''    let m = match p[0] { "cut" => 0u8, "surv" => 1u8, "head" => 2u8, _ => panic!("--tiebreak MODE: cut, surv or head") };
    assert!(p.len() == if m == 0 { 4 } else { 6 }, "--tiebreak cut:M:LO:HI, surv:M:LO:HI:N:E or head:M:LO:HI:T:D (T, D in thousandths)");
    (m, p[1].parse().unwrap(), p[2].parse().unwrap(), p[3].parse().unwrap(), if m >= 1 { p[4].parse().unwrap() } else { 0 }, if m >= 1 { p[5].parse().unwrap() } else { 0 }) }'''
assert s.count(old) == 1; s = s.replace(old, new)
old = '''                let sx: Option<f32> = if tm == 0 { if cutoff_flag(x) { Some(0.0) } else { None } }
                    else if count_empty(x) <= te {'''
new = '''                let sx: Option<f32> = if tm == 0 { if cutoff_flag(x) { Some(0.0) } else { None } }
                    else if tm == 2 { let px = head_after(x); if px * 1000.0 >= tn as f32 { Some(1.0 - px) } else { None } }
                    else if count_empty(x) <= te {'''
assert s.count(old) == 1; s = s.replace(old, new)
old = '''                        let sz = if tm == 0 { if cutoff_flag(z) { 0.0 } else { 1.0 } } else { g2048::survive::survival(&t, z, tn) };
                        if sz > bs + 1e-6 || (bz != 0 && (sz - bs).abs() <= 1e-6 && qd > bq) { bz = z; br = r; bs = sz; bq = qd; } }'''
new = '''                        let sz = if tm == 0 { if cutoff_flag(z) { 0.0 } else { 1.0 } } else if tm == 2 { 1.0 - head_after(z) } else { g2048::survive::survival(&t, z, tn) };
                        if tm == 2 && sz < sx + te as f32 / 1000.0 { continue; }
                        if sz > bs + 1e-6 || (bz != 0 && (sz - bs).abs() <= 1e-6 && qd > bq) { bz = z; br = r; bs = sz; bq = qd; } }'''
assert s.count(old) == 1; s = s.replace(old, new)
# parity check: G2048_HEADTEST=FILE (u64 boards) prints head_logit of each and exits
a = '    let tiebreak: Option<(u8, f32, u64, u64, u32, u32)> = opt("--tiebreak").map(|x| parse_tiebreak(&x));'
assert s.count(a) == 1
s = s.replace(a, a + '''
    if let Ok(f) = std::env::var("G2048_HEADTEST") { let d = std::fs::read(&f).unwrap();
        for c in d.chunks_exact(8) { let b = u64::from_le_bytes(c.try_into().unwrap()); println!("{:016x} {:.6} {:.6}", b, head_logit(b), head_after(b)); } return; }''')
open(f, 'w').write(s); print('patched')
