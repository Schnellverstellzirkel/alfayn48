// rulepol_a.rs (techniques agent A, 2026-11-24, round 4 play arm): uni8q's mask replaced by a learned rule (a tree on board features in the
// table's frame) plus the exception list of the training games, and no advice on boards whose coarse class was never seen. A port of
// scratchpad rule/rl.py features() and tree.py predict(); ruleapply --check compares it with the Python tree board by board.
// Directions: 0 left, 1 right, 2 up, 3 down (board.rs t.mv), cell i = nibble i, row-major 4r + c.
use g2048::{board::*, blku::UMask, blkt::fsym};
use std::collections::{HashMap, HashSet};

pub struct RulePol { names: Vec<String>, nodes: Vec<(i32, i32, i32, i32)>, pub exc: HashMap<u64, u8>, cls: HashSet<[u8; 27]>, perms: Vec<[usize; 4]> }

fn nbs(i: usize) -> Vec<usize> { let mut v = vec![]; let ii = i as i32;
    for j in [ii - 4, ii + 4, if i % 4 != 0 { ii - 1 } else { -1 }, if i % 4 != 3 { ii + 1 } else { -1 }] { if (0..16).contains(&j) { v.push(j as usize); } } v }
fn cellsof(b: u64) -> [i32; 16] { std::array::from_fn(|i| ((b >> (4 * i)) & 15) as i32) }
fn argmax(a: &[i32; 16]) -> usize { let mut k = 0; for i in 1..16 { if a[i] > a[k] { k = i; } } k }
// one line slide toward position 0: new line, merges, max merged exponent
fn slide(l: [i32; 4]) -> ([i32; 4], i32, i32) { let t: Vec<i32> = l.iter().copied().filter(|&v| v != 0).collect(); let mut o = vec![]; let (mut k, mut c, mut mx) = (0, 0, 0);
    while k < t.len() { if k + 1 < t.len() && t[k] == t[k + 1] { let v = (t[k] + 1).min(15); o.push(v); c += 1; mx = mx.max(v); k += 2; } else { o.push(t[k]); k += 1; } }
    let mut r = [0; 4]; for (i, v) in o.into_iter().enumerate() { r[i] = v; } (r, c, mx) }
fn lines(d: usize) -> [[usize; 4]; 4] { std::array::from_fn(|r| std::array::from_fn(|c| match d { 0 => 4 * r + c, 1 => 4 * r + 3 - c, 2 => 4 * c + r, _ => 4 * (3 - c) + r })) }
fn mv(c: &[i32; 16], d: usize) -> ([i32; 16], i32, i32) { let mut o = [0; 16]; let (mut cn, mut mx) = (0, 0);
    for ln in lines(d) { let (r, k, m) = slide([c[ln[0]], c[ln[1]], c[ln[2]], c[ln[3]]]); for q in 0..4 { o[ln[q]] = r[q]; } cn += k; mx = mx.max(m); } (o, cn, mx) }
fn relational(a: &[i32; 16]) -> Vec<(&'static str, i32)> {
    let nb: Vec<Vec<usize>> = (0..16).map(nbs).collect(); let mut eq = 0;
    for i in 0..16 { for &j in &nb[i] { if j > i && a[i] == a[j] && a[i] > 0 { eq += 1; } } }
    let mut cur = argmax(a); let mut val = a[cur]; let mut vis = [false; 16]; vis[cur] = true; let mut run = 1; let mut alive = true;
    for _ in 0..15 { let mut nxt: i32 = -1;
        for k in 0..4 { if k < nb[cur].len() && alive && nxt < 0 { let j = nb[cur][k]; if a[j] == val - 1 && !vis[j] && val > 1 { nxt = j as i32; } } }
        alive = nxt >= 0; if alive { cur = nxt as usize; val -= 1; vis[cur] = true; run += 1; } }
    let (runv, endv) = (run, val); let (mut ne, mut nbest, mut neq) = (0, 0, 0);
    for k in 0..4 { let v = if k < nb[cur].len() && !vis[nb[cur][k]] { a[nb[cur][k]] } else { -1 }; if v == 0 { ne += 1; } if v == val { neq += 1; } nbest = nbest.max(if v < val { v } else { 0 }); }
    let endgap = val - nbest;
    let mut cur = argmax(a); let mut val = a[cur]; let mut vis = [false; 16]; vis[cur] = true; let mut run = 1; let mut gaps = 0;
    for _ in 0..15 { let (mut bv, mut bc) = (-1, 0usize);
        for k in 0..4 { if k < nb[cur].len() { let j = nb[cur][k]; let mut v = if !vis[j] { a[j] } else { -1 }; if !(v < val && v > 0) { v = -1; } if v > bv { bv = v; bc = j; } } }
        if bv > 0 { gaps += val - bv - 1; cur = bc; val = bv; vis[cur] = true; run += 1; } }
    let p1024 = (0..16).find(|&i| a[i] == 10).map_or(16, |i| i as i32);
    vec![("eqn", eq), ("run", runv), ("endv", endv), ("endemp", ne), ("endeq", neq), ("endgap", endgap), ("mono", run), ("monogap", gaps), ("monoend", val), ("p1024", p1024)]
}
/// the 27-byte coarse class: cells of 256 and up (0 elsewhere), row 1 cell by cell, counts of each value 2 to 128 in rows 2 and 3
pub fn coarse(tb: u64) -> [u8; 27] { let c = cellsof(tb); let mut k = [0u8; 27]; for i in 0..16 { k[i] = if c[i] >= 8 { c[i] as u8 } else { 0 }; } for i in 0..4 { k[16 + i] = c[4 + i] as u8; }
    for v in 1..8 { k[19 + v] = (8..16).filter(|&i| c[i] == v as i32).count() as u8; } k }
/// the list word of rulex: per move d2 of tb, 16 bits (in the list, 2-spawns in the list, 4-spawns in the list, empty cells)
pub fn listword(um: &UMask, t: &Tables, tb: u64) -> u64 { let mut lw = 0u64;
    for d2 in 0..4 { let y = t.mv(tb, d2).0; if y == tb { continue; } let inl = um.t.locate(y).is_some() as u64; let (mut n2, mut n4, mut ne) = (0u64, 0u64, 0u64);
        for c in 0..16 { if (y >> (4 * c)) & 15 != 0 { continue; } ne += 1; n2 += um.t.locate(y | 1u64 << (4 * c)).is_some() as u64; n4 += um.t.locate(y | 2u64 << (4 * c)).is_some() as u64; }
        lw |= (inl | n2 << 1 | n4 << 6 | ne << 11) << (16 * d2); } lw }
pub fn features(tb: u64, lw: u64) -> HashMap<String, i32> {
    let c = cellsof(tb); let mut f: HashMap<String, i32> = HashMap::new(); let s: i64 = c.iter().map(|&v| if v > 0 { 1i64 << v } else { 0 }).sum();
    for i in 0..16 { f.insert(format!("c{i}"), c[i]); } f.insert("empty".into(), c.iter().filter(|&&v| v == 0).count() as i32);
    let sm: [i32; 16] = std::array::from_fn(|i| if c[i] < 8 { c[i] } else { 0 }); let sa = argmax(&sm); f.insert("stubv".into(), sm[sa]); f.insert("stubc".into(), sa as i32);
    f.insert("smod".into(), ((s % 256) / 2) as i32);
    let c8 = (0..16).find(|&i| c[i] == 8).map_or(16, |i| i as i32); let c9 = (0..16).find(|&i| c[i] == 9).map_or(16, |i| i as i32);
    f.insert("c256".into(), c8); f.insert("c512".into(), c9);
    let md = |a: i32, b: i32| if a < 16 && b < 16 { (a / 4 - b / 4).abs() + (a % 4 - b % 4).abs() } else { 9 };
    f.insert("d256_512".into(), md(c8, c9)); f.insert("dstub256".into(), md(sa as i32, c8));
    for v in 1..8 { f.insert(format!("bag{v}"), (8..16).filter(|&i| sm[i] == v).count() as i32); }
    for (d, nm) in ["L", "R", "U", "D"].iter().enumerate() {
        let (a, cn, mx) = mv(&c, d); let leg = a != c;
        f.insert(format!("leg{nm}"), leg as i32); f.insert(format!("mer{nm}"), cn); f.insert(format!("emp{nm}"), a.iter().filter(|&&v| v == 0).count() as i32); f.insert(format!("mx{nm}"), mx);
        f.insert(format!("ck{nm}"), (0..16).filter(|&i| c[i] >= 8 && a[i] == c[i]).count() as i32);
        f.insert(format!("row0{nm}"), (0..4).all(|i| a[i] == c[i]) as i32); f.insert(format!("row1{nm}"), (4..8).all(|i| a[i] == c[i]) as i32);
        for (k, v) in relational(&a) { f.insert(format!("{k}{nm}"), if leg { v } else if k != "p1024" { -1 } else { 17 } + 1); }
        let w = (lw >> (16 * d)) & 0xffff; let n2 = ((w >> 1) & 31) as i32; let n4 = ((w >> 6) & 31) as i32; let ne = ((w >> 11) & 31) as i32;
        f.insert(format!("inl{nm}"), (w & 1) as i32); f.insert(format!("sp2{nm}"), n2); f.insert(format!("sp4{nm}"), n4); f.insert(format!("spx{nm}"), ne - n2);
        f.insert(format!("sh{nm}"), if ne > 0 { (16 * n2) / ne.max(1) } else { 0 });
    }
    f }
impl RulePol {
    pub fn open(dir: &str) -> RulePol {
        let names: Vec<String> = std::fs::read_to_string(format!("{dir}/names.txt")).unwrap().lines().map(|s| s.to_string()).collect();
        let nodes = std::fs::read_to_string(format!("{dir}/nodes.txt")).unwrap().lines().map(|l| { let p: Vec<i32> = l.split_whitespace().map(|x| x.parse().unwrap()).collect(); (p[1], p[2], p[3], p[4]) }).collect();
        let e: Vec<u64> = std::fs::read(format!("{dir}/exc.bin")).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        let exc = e.chunks_exact(2).map(|p| (p[0], p[1] as u8)).collect();
        let cls = std::fs::read(format!("{dir}/cls.bin")).unwrap().chunks_exact(27).map(|c| c.try_into().unwrap()).collect();
        let mut perms = vec![]; for a in 0..4 { for b in 0..4 { for c in 0..4 { for d in 0..4 { if a != b && a != c && a != d && b != c && b != d && c != d { perms.push([a, b, c, d]); } } } } }
        RulePol { names, nodes, exc, cls, perms } }
    /// the tree's move order (index into the 24 permutations, lexicographic as itertools) for a board in the table's frame
    pub fn perm(&self, tb: u64, lw: u64) -> usize { self.nodes[self.leaf(tb, lw)].1 as usize }
    /// the node id (line of nodes.txt) where the tree path of a board in the table's frame ends
    pub fn leaf(&self, tb: u64, lw: u64) -> usize { let f = features(tb, lw); let x: Vec<i32> = self.names.iter().map(|n| *f.get(n).unwrap_or_else(|| panic!("feature {n} not ported"))).collect();
        let mut i = 0usize; loop { let (fi, v, l, r) = self.nodes[i]; if fi < 0 { return i; } i = if x[fi as usize] <= v { l as usize } else { r as usize }; } }
    /// the leaf id on the REAL board b: None when uni8q's frame is not found or the coarse class is unseen
    pub fn leaf_of(&self, um: &UMask, t: &Tables, b: u64) -> Option<usize> { let (_, _, _, _, _, tt) = um.t.locate(b)?; let tb = if tt == 0 { b } else { fsym(b, tt) };
        if !self.seen(tb) { return None; } Some(self.leaf(tb, listword(um, t, tb))) }
    pub fn seen(&self, tb: u64) -> bool { self.cls.contains(&coarse(tb)) }
    /// the allowed moves on the REAL board b (as UMask::advise): None when uni8q's frame is not found or the class is unseen (the search decides)
    pub fn advise(&self, um: &UMask, t: &Tables, b: u64) -> Option<([bool; 4], u8)> {
        let (_, _, _, _, _, tt) = um.t.locate(b)?; let tb = if tt == 0 { b } else { fsym(b, tt) };
        if !self.seen(tb) { return None; }
        let (m, kind) = if let Some(&m) = self.exc.get(&tb) { (m, 1u8) } else {
            let lw = listword(um, t, tb); let l: u8 = (0..4).filter(|&d| t.mv(tb, d).0 != tb).fold(0, |a, d| a | 1 << d); let inl = (0..4).filter(|&d| (lw >> (16 * d)) & 1 == 1).fold(0u8, |a, d| a | 1 << d) & l;
            let le = if inl != 0 { inl } else { l }; let p = self.perms[self.perm(tb, lw)]; match p.iter().find(|&&d| le >> d & 1 == 1) { Some(&d) => (1u8 << d, 2u8), None => return None } };
        let ok: Vec<u64> = (0..4).filter(|&d2| m >> d2 & 1 == 1).map(|d2| t.mv(tb, d2).0).collect(); let mut out = [false; 4]; let mut any = false;
        for d in 0..4 { let y = t.mv(b, d).0; if y != b && ok.contains(&(if tt == 0 { y } else { fsym(y, tt) })) { out[d] = true; any = true; } }
        if any { Some((out, kind)) } else { None } }
}
