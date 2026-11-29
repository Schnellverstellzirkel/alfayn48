//! Correctness checks of the board, the network and the search against independent reference code.
use g2048::{board::*, net::*, search::Search};

fn cells(b: u64) -> [[u32; 4]; 4] {
    let mut g = [[0; 4]; 4];
    for r in 0..4 { for c in 0..4 { g[r][c] = ((b >> (4 * (4 * r + c))) & 0xF) as u32; } }
    g
}
fn pack(g: [[u32; 4]; 4]) -> u64 {
    let mut b = 0u64;
    for r in 0..4 { for c in 0..4 { b |= (g[r][c] as u64) << (4 * (4 * r + c)); } }
    b
}
/// reference move on a 4x4 grid: dir 0 left, 1 right, 2 up, 3 down; 15 + 15 does not merge (the 4-bit cap)
fn ref_move(b: u64, dir: usize) -> (u64, u32) {
    let g = cells(b); let mut out = [[0u32; 4]; 4]; let mut score = 0;
    for k in 0..4 {
        // read line k in the direction of the move, so index 0 is where tiles slide to
        let idx = |i: usize| -> (usize, usize) { match dir { 0 => (k, i), 1 => (k, 3 - i), 2 => (i, k), _ => (3 - i, k) } };
        let line: Vec<u32> = (0..4).map(|i| { let (r, c) = idx(i); g[r][c] }).filter(|&x| x != 0).collect();
        let mut res = Vec::new(); let mut i = 0;
        while i < line.len() {
            if i + 1 < line.len() && line[i] == line[i + 1] && line[i] != 15 { res.push(line[i] + 1); score += 1 << (line[i] + 1); i += 2; }
            else { res.push(line[i]); i += 1; }
        }
        for (i, &v) in res.iter().enumerate() { let (r, c) = idx(i); out[r][c] = v; }
    }
    (pack(out), score)
}
fn rand_board(rng: &mut Rng, maxe: u32, pempty: u32) -> u64 {
    let mut b = 0u64;
    for i in 0..16 { if rng.below(100) >= pempty { b |= ((1 + rng.below(maxe)) as u64) << (4 * i); } }
    b
}

#[test]
fn moves_match_reference() {
    let t = Tables::new(); let mut rng = Rng(1);
    for n in 0..300_000 {
        let b = rand_board(&mut rng, if n % 2 == 0 { 15 } else { 4 }, 30);
        for d in 0..4 { assert_eq!(t.mv(b, d), ref_move(b, d), "board {b:016x} dir {d}"); }
    }
}

#[test]
fn symmetries_are_the_8_grid_maps() {
    let mut rng = Rng(2);
    for _ in 0..10_000 {
        let b = rand_board(&mut rng, 15, 20); let g = cells(b);
        let s = syms(b);
        // expected order: id, mirror columns, mirror rows, rotate 180, transpose, transpose then mirror columns, ...
        let maps: [fn(usize, usize) -> (usize, usize); 8] = [
            |r, c| (r, c), |r, c| (r, 3 - c), |r, c| (3 - r, c), |r, c| (3 - r, 3 - c),
            |r, c| (c, r), |r, c| (c, 3 - r), |r, c| (3 - c, r), |r, c| (3 - c, 3 - r)];
        // the network sums over all 8, so only the set matters: syms() must be exactly the dihedral group of the grid
        let mut want: Vec<u64> = maps.iter().map(|m| { let mut e = [[0u32; 4]; 4];
            for r in 0..4 { for c in 0..4 { let (sr, sc) = m(r, c); e[r][c] = g[sr][sc]; } } pack(e) }).collect();
        let mut got = s.to_vec(); want.sort(); got.sort();
        assert_eq!(got, want, "{b:016x}");
    }
}

fn rand_net(net: &str, seed: u64) -> Net {
    let n = patterns(net).len() << (4 * patterns(net)[0].len());
    let mut rng = Rng(seed);
    Net::from_weights((0..n).map(|_| (rng.below(2001) as f32 - 1000.0) * 0.01).collect::<Vec<f32>>(), net)
}

#[test]
fn value_is_symmetric() {
    let net = rand_net("4x6", 3); let mut rng = Rng(4);
    for _ in 0..20_000 {
        let b = rand_board(&mut rng, 15, 30); let v = net.v(b);
        for x in syms(b) { assert!((net.v(x) - v).abs() <= 1e-3 * (1.0 + v.abs()), "{b:016x}"); }
    }
}

/// plain recursive expectimax in f64 with no cache and no pruning
fn ref_value(net: &Net, t: &Tables, a: u64, depth: u32) -> f64 {
    if depth == 0 { return net.v(a) as f64; }
    let mut sum = 0.0; let mut n = 0;
    for i in 0..16 {
        if (a >> (4 * i)) & 0xF != 0 { continue; }
        n += 1;
        for (tile, p) in [(1u64, 0.9), (2u64, 0.1)] {
            let s = a | (tile << (4 * i));
            let mut best: Option<f64> = None;
            for d in 0..4 { let (x, r) = t.mv(s, d); if x != s { let v = r as f64 + ref_value(net, t, x, depth - 1); best = Some(best.map_or(v, |b: f64| b.max(v))); } }
            sum += p * best.unwrap_or(0.0);
        }
    }
    sum / n as f64
}

#[test]
fn search_matches_reference_and_cache_is_exact() {
    let net = rand_net("4x6", 5); let t = Tables::new(); let mut rng = Rng(6);
    let with = Search::new(&net, &t); let without = Search { cache: false, ..with };
    for k in 0..400 {
        let b = spawn(rand_board(&mut rng, 9, 55), &mut rng);
        let depth = 1 + (k % 2) as u32;
        for d in 0..4 {
            let (x, _) = t.mv(b, d); if x == b { continue; }
            let r = ref_value(&net, &t, x, depth);
            Search::clear_cache();
            let a = with.chance(x, depth); let a2 = with.chance(x, depth);   // second call is a cache hit
            let c = without.chance(x, depth);
            assert!((a as f64 - r).abs() <= 1e-4 * (1.0 + r.abs()), "{x:016x} depth {depth}: {a} vs {r}");
            assert_eq!(a.to_bits(), c.to_bits(), "cache changed a value");
            assert_eq!(a.to_bits(), a2.to_bits(), "cache hit differs");
        }
    }
}

#[test]
fn ply1_is_greedy() {
    let net = rand_net("4x6", 7); let t = Tables::new(); let mut rng = Rng(8);
    let s = Search::new(&net, &t);
    for _ in 0..50_000 {
        let b = rand_board(&mut rng, 12, 40);
        let mut best: Option<(f32, usize)> = None;
        for d in 0..4 { let (x, r) = t.mv(b, d); if x != b { let v = r as f32 + net.v(x); if best.map_or(true, |(bv, _)| v > bv) { best = Some((v, d)); } } }
        assert_eq!(s.choose(b, 1).map(|c| c.2), best.map(|c| c.1));
    }
}

#[test]
fn spawn_distribution() {
    // 2 with probability 0.9, 4 with 0.1, uniform over empty cells
    let mut rng = Rng(9); let b = 0x0000_1200_0300_0045u64; let n = 2_000_000;
    let mut cnt = [[0u32; 2]; 16];
    for _ in 0..n { let s = spawn(b, &mut rng); let x = s ^ b; let i = x.trailing_zeros() as usize / 4; cnt[i][((x >> (4 * i)) as usize & 0xF) - 1] += 1; }
    let empties: Vec<usize> = (0..16).filter(|&i| (b >> (4 * i)) & 0xF == 0).collect();
    for i in 0..16 {
        let c = cnt[i][0] + cnt[i][1];
        if !empties.contains(&i) { assert_eq!(c, 0); continue; }
        let p = 1.0 / empties.len() as f64; let sd = (n as f64 * p * (1.0 - p)).sqrt();
        assert!((c as f64 - n as f64 * p).abs() < 5.0 * sd, "cell {i}");
        let f4 = cnt[i][1] as f64 / c as f64; assert!((f4 - 0.1).abs() < 5.0 * (0.09 / c as f64).sqrt(), "cell {i} p4 {f4}");
    }
}

#[test]
fn detects_65536_merge() {
    // two 32768 in a row with a gap between them merge; separated by another tile they do not
    assert!(can_make_65536(0x0000_0000_0000_F0F0));
    assert!(!can_make_65536(0x0000_0000_0000_F1F0));
    assert!(can_make_65536(0x000F_0000_000F_0000));   // same column, two rows apart (rows 1 and 3)
    assert!(!can_make_65536(0x0000_0000_0000_E0F0));
}

#[test]
fn search_matches_reference_at_ply4() {
    // depth 3 = 4-ply, the depth that loses to 2-ply and 3-ply on the bank
    let net = rand_net("4x6", 11); let t = Tables::new(); let mut rng = Rng(12);
    let with = Search::new(&net, &t); let without = Search { cache: false, ..with };
    for _ in 0..12 {
        let b = spawn(rand_board(&mut rng, 10, 45), &mut rng);
        Search::clear_cache();
        for d in 0..4 {
            let (x, _) = t.mv(b, d); if x == b { continue; }
            let r = ref_value(&net, &t, x, 3);
            let a = with.chance(x, 3); let c = without.chance(x, 3);
            assert!((a as f64 - r).abs() <= 1e-4 * (1.0 + r.abs()), "{x:016x} depth 3: {a} vs {r}");
            assert_eq!(a.to_bits(), c.to_bits(), "cache changed a value at depth 3");
        }
    }
}

#[test]
fn cache_is_per_network() {
    // two networks searched in turn on one thread must not share cached values (the eval "3,3d" case)
    let n1 = rand_net("4x6", 21); let n2 = rand_net("4x6", 22); let t = Tables::new(); let mut rng = Rng(23);
    let (a, b) = (Search::new(&n1, &t), Search::new(&n2, &t));
    let (ra, rb) = (Search { cache: false, ..a }, Search { cache: false, ..b });
    for _ in 0..200 {
        let x = spawn(rand_board(&mut rng, 10, 50), &mut rng);
        assert_eq!(a.choose(x, 3).map(|c| c.2), ra.choose(x, 3).map(|c| c.2));
        assert_eq!(b.choose(x, 3).map(|c| c.2), rb.choose(x, 3).map(|c| c.2));
    }
}
