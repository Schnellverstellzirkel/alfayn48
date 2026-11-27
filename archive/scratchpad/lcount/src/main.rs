//! lcount WEIGHTS NET GAMES SEED POOL: replays the games of `luck ... 3 --pool POOL` (3-ply, fast path) with a copy of
//! the fast search of src/search.rs that counts what it does. Same tables sizes (2^12 and 2^13), same seeds.
use g2048::{board::*, net::{Net, idx8, syms}};
use std::collections::HashSet;
#[derive(Default, Debug)]
struct Cnt { moves: u64, fbest: [u64; 3], mv: u64, fch: [u64; 3], tthit: [u64; 3], flast: u64, slots: u64, lc_ready: u64, lc_pend: u64, evals: u64,
    batches: u64, w_idx: u64, w_uniq: u64, l_uniq: u64, p4k: u64, p2m: u64, eval_lines: u64, prev_shared: u64, max_batch: u64, b_hist: [u64; 9] }
struct Ctx { tt: Vec<(u64, u32, f32)>, tsh: u32, lc: Vec<(u64, u32, u32)>, lsh: u32, todo: Vec<u64>, tv: Vec<f32>, idx: Vec<u32>, c: Cnt,
    seen_leaf: HashSet<u64>, seen_d1: HashSet<u64>, scratch: Vec<u64>, prev_lines: Vec<u64>, uniq_leaf: u64, uniq_d1: u64 }
struct S<'a> { net: &'a Net, t: &'a Tables }
impl<'a> S<'a> {
    fn fbest(&self, c: &mut Ctx, s: u64, depth: u32) -> Option<(f32, usize)> {
        c.c.fbest[depth as usize] += 1;
        let mut best: Option<(f32, usize)> = None;
        for d in 0..4 {
            let (x, r) = self.t.mv(s, d); c.c.mv += 1;
            if x == s { continue; }
            let v = r as f32 + if depth == 0 { unreachable!() } else { self.fchance(c, x, depth) };
            if best.map_or(true, |(bv, _)| v > bv) { best = Some((v, d)); }
        }
        best
    }
    fn fchance(&self, c: &mut Ctx, a: u64, depth: u32) -> f32 {
        c.c.fch[depth as usize] += 1;
        let k = ((a ^ (depth as u64).wrapping_mul(0x9E3779B97F4A7C15)).wrapping_mul(0xD6E8FEB86659FD93) >> c.tsh) as usize;
        let e = c.tt[k];
        if e.0 == a && e.1 == depth { c.c.tthit[depth as usize] += 1; return e.2; }
        let v = if depth == 1 { if c.seen_d1.insert(a) { c.uniq_d1 += 1; } self.flast(c, a) } else {
            let ne = count_empty(a);
            if ne == 0 { self.net.v(a) } else {
                let mut sum = 0.0f64;
                for i in 0..16 {
                    if (a >> (4 * i)) & 0xF != 0 { continue; }
                    for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] {
                        let s = a | (tile << (4 * i));
                        sum += p * self.fbest(c, s, depth - 1).map_or(0.0, |(v, _)| v) as f64;
                    }
                }
                (sum / ne as f64) as f32
            }
        };
        c.tt[k] = (a, depth, v);
        v
    }
    fn flast(&self, c: &mut Ctx, a: u64) -> f32 {
        c.c.flast += 1;
        let ne = count_empty(a);
        if ne == 0 { return self.net.v(a); }
        let mut rs = [0f32; 120]; let mut val = [0f32; 120]; let mut src = [u32::MAX; 120]; let mut cnt = [0u8; 32];
        let (mut n, mut ns) = (0usize, 0usize);
        c.todo.clear();
        for i in 0..16 {
            if (a >> (4 * i)) & 0xF != 0 { continue; }
            for tile in [1u64, 2u64] {
                let s = a | (tile << (4 * i)); let n0 = n;
                for d in 0..4 {
                    let (x, r) = self.t.mv(s, d); c.c.mv += 1;
                    if x == s { continue; }
                    rs[n] = r as f32; c.c.slots += 1;
                    let h = (x.wrapping_mul(0x9E3779B97F4A7C15) >> c.lsh) as usize;
                    let e = &mut c.lc[h];
                    if e.0 == x { if e.2 == 0 { val[n] = f32::from_bits(e.1); c.c.lc_ready += 1; } else { src[n] = e.1; c.c.lc_pend += 1; } }
                    else { src[n] = c.todo.len() as u32; *e = (x, c.todo.len() as u32, 1); c.todo.push(x); }
                    n += 1;
                }
                cnt[ns] = (n - n0) as u8; ns += 1;
            }
        }
        let m = c.todo.len();
        if m > 0 {
            self.net.v_batch(&c.todo, &mut c.tv[..m], &mut c.idx);
            // locality counts of this batch (the addresses of v_batch, computed again)
            let wp = self.net.w.as_ptr() as u64;
            c.scratch.clear();
            for &b in &c.todo {
                if c.seen_leaf.insert(b) { c.uniq_leaf += 1; }
                let base = self.net.stage_base(b);
                let s0 = c.scratch.len();
                for x in syms(b) { let i8 = idx8(x); for p in 0..8 { c.scratch.push(wp + 4 * (base + ((p << 24) | i8[p])) as u64); } }
                let mut l: Vec<u64> = c.scratch[s0..].iter().map(|a| a >> 6).collect(); l.sort(); l.dedup(); c.c.eval_lines += l.len() as u64;
            }
            c.c.batches += 1; c.c.w_idx += c.scratch.len() as u64; c.c.max_batch = c.c.max_batch.max(m as u64); c.c.b_hist[(m.min(128) + 15) / 16] += 1;
            c.scratch.sort(); c.scratch.dedup(); c.c.w_uniq += c.scratch.len() as u64;
            let mut l: Vec<u64> = c.scratch.iter().map(|a| a >> 6).collect(); l.dedup(); c.c.l_uniq += l.len() as u64;
            c.c.prev_shared += l.iter().filter(|x| c.prev_lines.binary_search(x).is_ok()).count() as u64;
            let mut p: Vec<u64> = l.iter().map(|a| a >> 6).collect(); p.dedup(); c.c.p4k += p.len() as u64;
            let mut q: Vec<u64> = p.iter().map(|a| a >> 9).collect(); q.dedup(); c.c.p2m += q.len() as u64;
            c.prev_lines = l;
            for k in 0..m {
                let v = c.tv[k];
                let x = c.todo[k]; let h = (x.wrapping_mul(0x9E3779B97F4A7C15) >> c.lsh) as usize;
                let e = &mut c.lc[h];
                if e.0 == x && e.2 == 1 { *e = (x, v.to_bits(), 0); }
            }
            c.c.evals += m as u64;
            for j in 0..n { if src[j] != u32::MAX { val[j] = c.tv[src[j] as usize]; } }
        }
        let mut sum = 0.0f64; let mut j = 0;
        for k in 0..ns {
            let mut best: Option<f32> = None;
            for _ in 0..cnt[k] { let v = rs[j] + val[j]; if best.map_or(true, |bv| v > bv) { best = Some(v); } j += 1; }
            sum += (if k & 1 == 0 { 0.9f64 } else { 0.1f64 }) * best.unwrap_or(0.0) as f64;
        }
        (sum / ne as f64) as f32
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t = Tables::new();
    let games: u64 = a[3].parse().unwrap(); let seed: u64 = a[4].parse().unwrap();
    let pool: Vec<u64> = std::fs::read(&a[5]).unwrap().chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
    let (tb, lb): (u32, u32) = (std::env::var("TTBITS").map_or(12, |v| v.parse().unwrap()), std::env::var("LCBITS").map_or(13, |v| v.parse().unwrap()));
    let net = Net::load(&a[1], &a[2]);
    let s = S { net: &net, t: &t };
    let mut c = Ctx { tt: vec![(u64::MAX, 0, 0.0); 1 << tb], tsh: 64 - tb, lc: vec![(u64::MAX, 0, 0); 1 << lb], lsh: 64 - lb, todo: Vec::new(), tv: vec![0.0; 128], idx: Vec::new(), c: Cnt::default(),
        seen_leaf: HashSet::new(), seen_d1: HashSet::new(), scratch: Vec::new(), prev_lines: Vec::new(), uniq_leaf: 0, uniq_d1: 0 };
    let (mut wins, mut tot_moves, mut score_sum, mut ne_sum) = (0u64, 0u64, 0u64, 0u64);
    let mut per_game = String::new();
    for g in 0..games {
        let mut rng = Rng(seed ^ ((g + 1).wrapping_mul(0x9E3779B97F4A7C15))); let mut b = pool[g as usize];
        let (mut moves, mut score) = (0u64, 0u64);
        c.seen_leaf.clear(); c.seen_d1.clear();
        loop {
            if max_exp(b) >= 15 { wins += 1; break; }
            ne_sum += count_empty(b) as u64;
            let Some((_, d)) = s.fbest(&mut c, b, 2) else { break };
            let (x, rr) = t.mv(b, d);
            score += rr as u64; moves += 1;
            b = spawn(x, &mut rng);
            s.fbest(&mut c, b, 1);
        }
        tot_moves += moves; score_sum += score;
        per_game += &format!("{moves} {score}\n");
    }
    c.c.moves = tot_moves;
    std::fs::write(a.get(6).map_or("/dev/null", |x| x.as_str()), per_game).unwrap();
    let k = &c.c; let m = k.moves as f64;
    println!("games {games} wins {wins} moves {} score {score_sum} | tables 2^{tb} and 2^{lb}", k.moves);
    println!("per move: empty cells of the board to move {:.2}", ne_sum as f64 / m);
    println!("per move: fbest calls d2 {:.2} d1 {:.2} | move generations (mv) {:.1} = {:.1} row-table reads", k.fbest[2] as f64 / m, k.fbest[1] as f64 / m, k.mv as f64 / m, 8.0 * k.mv as f64 / m);
    println!("per move: chance nodes d2 {:.2} (tt hits {:.2}) d1 {:.2} (tt hits {:.2}, expanded {:.2}, first time in the game {:.2})", k.fch[2] as f64 / m, k.tthit[2] as f64 / m, k.fch[1] as f64 / m, k.tthit[1] as f64 / m, k.flast as f64 / m, c.uniq_d1 as f64 / m);
    println!("per move: leaf references {:.1} | leaf table hits {:.1} | same leaf twice in one batch {:.1} | network evaluations {:.1} (first time in the game {:.1})", k.slots as f64 / m, k.lc_ready as f64 / m, k.lc_pend as f64 / m, k.evals as f64 / m, c.uniq_leaf as f64 / m);
    println!("per move: weight reads {:.0} | batches {:.2}, {:.1} evaluations per batch, largest {}", k.w_idx as f64 / m, k.batches as f64 / m, k.evals as f64 / k.batches as f64, k.max_batch);
    println!("batch sizes (0, 1-16, 17-32, ...): {:?}", k.b_hist);
    println!("per evaluation: 64 weight reads on {:.1} distinct 64-byte lines", k.eval_lines as f64 / k.evals as f64);
    println!("per batch: {:.0} weight reads, {:.0} distinct weights, {:.0} distinct lines, {:.0} distinct 4 KiB pages, {:.0} distinct 2 MiB pages, {:.0} lines also in the batch before", k.w_idx as f64 / k.batches as f64, k.w_uniq as f64 / k.batches as f64, k.l_uniq as f64 / k.batches as f64, k.p4k as f64 / k.batches as f64, k.p2m as f64 / k.batches as f64, k.prev_shared as f64 / k.batches as f64);
    println!("per move: distinct lines summed over batches {:.0}", k.l_uniq as f64 / m);
}
