//! gputd OUT GAMES SEED [--shapes lines,squares,L,T,S] [--stages E,..] [--sums S,..] [--big L5@3,..] [--load FILE] [--freeze S]
//!       [--pool FILE [--pstages W,W,W,W,W]] [--restart P] [--endat E] [--beta B] [--rounds R] [--raw] [--rawout FILE] [--inflight K] [--launch STEPS] [--layout FILE]
//!       [--eval G [--ahead K] [--evalsums] [--evalpool FILE [--evalmin E] [--evalmax E]] [--evalend E] [--evalout FILE]]
//! The trainer of src/bin/tdlines.rs on the GPU (speed agent, 2026-11-18; kernel kernels/tdshapes.cu): 1-ply afterstate
//! temporal differences with the per-entry step of temporal coherence, tied symmetric entries, stages by largest tile
//! (--stages) and by tile sum (--sums), larger shapes per stage (--big NAME@STAGE). The same options mean the same as in
//! tdlines; the files are the same: --load reads a file written with --raw (or the 4-cell tables alone), OUT is written
//! as tdlines writes it (every entry and its images hold the shared value; without --raw the points already earned are
//! folded into the lines), and OUT.rK after round K when --rounds is more than 1.
//! Games: --restart P is the chance that a game starts from a board of the pools (classes of largest tile 1024 to 16384,
//! a class drawn by the weights of --pstages among the classes that hold boards); the others start from an empty board.
//! --pool FILE: the pools are an even sample of FILE (u64, zero words skipped, 65,536 per class) and P is 1 unless given.
//! Without --pool the pools are the trainer's own boards, taken when a game first holds a 1024, .. 16384 (4,096 per
//! class), as in tdlines; P is 0 unless given.
//! --endat E: a learning game ends when a tile of 2^E is made; the afterstate with that tile is worth 0 (nothing more to
//! come), so the values are the points to come until that tile or the end.
//! K games run in step (--inflight, default 16384), each on its own GPU thread, with shared weights and atomic adds.
//! The games of one step do not see each other's updates, so the step of an entry is capped at 1 / (games that hit
//! it in this step): see kernels/tdshapes.cu.
//! Not the same numbers as the CPU trainer (other random numbers, other order of the updates): the check is the reading
//! of the table that comes out.
use g2048::{args, board::*, cuda::Cuda};
const N: usize = 65536;
/// the base cells (row, column) of a shape, in index order: the definitions of src/bin/tdlines.rs (`base`, `big_base`)
fn base(name: &str) -> Vec<(i32, i32)> { match name {
    "lines" => vec![(0, 0), (0, 1), (0, 2), (0, 3)], "squares" => vec![(0, 0), (0, 1), (1, 0), (1, 1)], "L" => vec![(0, 0), (1, 0), (2, 0), (2, 1)],
    "T" => vec![(0, 0), (0, 1), (0, 2), (1, 1)], "S" => vec![(0, 1), (0, 2), (1, 0), (1, 1)],
    "L5" => vec![(0, 0), (1, 0), (2, 0), (3, 0), (3, 1)], "P5" => vec![(0, 0), (0, 1), (1, 0), (1, 1), (2, 0)], "Y5" => vec![(0, 0), (1, 0), (2, 0), (3, 0), (1, 1)],
    "C5" => vec![(0, 0), (0, 1), (0, 2), (1, 0), (1, 2)], "N5" => vec![(0, 0), (0, 1), (0, 2), (1, 2), (1, 3)], "R6" => vec![(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)],
    "A6" => vec![(0, 0), (0, 1), (0, 2), (0, 3), (1, 0), (1, 1)],   // ####/##.. (tdlines.rs of 2026-11-19 04:56)
    _ => panic!("unknown shape {name}: lines, squares, L, T, S, L5, P5, Y5, C5, N5, R6, A6") } }
/// the placements of a shape and, for every index, the smallest index among its images under the shape's own
/// symmetries: the construction of tdlines (`shape`, `big_shape`), for any count of cells
fn gen(name: &str) -> (Vec<Vec<usize>>, Vec<u32>) { let b = base(name); let k = b.len(); let mut places: Vec<Vec<usize>> = Vec::new(); let mut perms: Vec<Vec<usize>> = Vec::new(); let id: Vec<usize> = (0..k).collect();
    for sy in 0..8 { let im: Vec<(i32, i32)> = b.iter().map(|&(r, c)| { let (r, c) = if sy & 4 != 0 { (c, r) } else { (r, c) }; (if sy & 2 != 0 { -r } else { r }, if sy & 1 != 0 { -c } else { c }) }).collect();
        let (r0, c0) = (im.iter().map(|x| x.0).min().unwrap(), im.iter().map(|x| x.1).min().unwrap()); let im: Vec<(i32, i32)> = im.iter().map(|x| (x.0 - r0, x.1 - c0)).collect();
        let (h, w) = (im.iter().map(|x| x.0).max().unwrap() + 1, im.iter().map(|x| x.1).max().unwrap() + 1);
        for dr in 0..=(4 - h) { for dc in 0..=(4 - w) { let p: Vec<usize> = im.iter().map(|x| (4 * (x.0 + dr) + x.1 + dc) as usize).collect(); let mut set = p.clone(); set.sort();
            match places.iter().find(|q| { let mut s = (*q).clone(); s.sort(); s == set }) {
                None => places.push(p),
                Some(q) => { let pm: Vec<usize> = (0..k).map(|i| q.iter().position(|&x| x == p[i]).unwrap()).collect(); if pm != id && !perms.contains(&pm) { perms.push(pm); } } } } } }
    loop { let mut add: Vec<Vec<usize>> = Vec::new();
        for a in &perms { for c in &perms { let m: Vec<usize> = (0..k).map(|i| a[c[i]]).collect(); if m != id && !perms.contains(&m) && !add.contains(&m) { add.push(m); } } }
        if add.is_empty() { break; } perms.extend(add); }
    let can: Vec<u32> = (0..1usize << (4 * k)).map(|i| { let mut best = i; for pm in &perms { let mut j = 0; for q in 0..k { j |= ((i >> (4 * q)) & 15) << (4 * pm[q]); } if j < best { best = j; } } best as u32 }).collect();
    (places, can) }
#[repr(C)] #[derive(Clone, Copy)] struct Feat { off: u32, can: u32, c: [u8; 6], n: u8, pad: u8 }
#[repr(C)] #[derive(Clone, Copy)] struct Game { b: u64, prev: u64, rng: u64, live: u32, pad: u32, top: u32, pad2: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct Par { ngames: i32, steps: i32, nse: i32, nss: i32, freeze: i32, cap: i32, endat: i32, selffeed: i32, beta: f32, se: [i32; 8], ss: [u32; 64], restart: f32, pw: [f32; 5], ahead: i32, bands: i32, tight_e: i32, tight_n: i32, tmap: [u8; 64] }
#[repr(C)] #[derive(Clone, Copy)] struct EGame { b: u64, rng: u64, live: u32, moves: u32 }
const PCAP: usize = 65536;
fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect(); let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone()); let flag = |k: &str| a.iter().any(|x| x == k);
    let (out, games, seed): (String, u64, u64) = (a[1].clone(), a[2].parse()?, a[3].parse()?);
    let names: Vec<String> = opt("--shapes").unwrap_or("lines".into()).split(',').map(|x| x.to_string()).collect();
    let stages: Vec<u32> = opt("--stages").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect());
    let sums: Vec<u32> = opt("--sums").map_or(Vec::new(), |x| x.split(',').map(|e| e.parse().unwrap()).collect()); let nbase = stages.len() + sums.len() + 1;
    // --tight E:S1,S2,..,Sk (the tight rule of tdlines, 2026-11-19): a board whose stage by tiles and sums is Sj and that has E or fewer
    // empty cells reads the twin stage N + j - 1 (N = stages without the rule). The stage blocks of the twins follow those of the N stages.
    let tight: Option<(u32, Vec<usize>)> = opt("--tight").map(|x| { let (e, l) = x.split_once(':').expect("--tight E:S1,S2,.."); (e.parse().unwrap(), l.split(',').map(|v| v.parse().unwrap()).collect()) });
    if let Some((_, l)) = &tight { assert!(l.iter().all(|&s| s < nbase) && (1..l.len()).all(|i| !l[..i].contains(&l[i])), "--tight: stages from 0 to {} once each", nbase - 1); }
    let nst = nbase + tight.as_ref().map_or(0, |t| t.1.len());
    assert!(stages.len() <= 8 && sums.len() <= 64 && nst <= 64, "at most 8 stages by largest tile and 64 stages in all (the limit of the rails reader)");
    let shapes: Vec<(Vec<Vec<usize>>, Vec<u32>)> = names.iter().map(|n| gen(n)).collect(); assert!(shapes.iter().all(|s| s.1.len() == N), "--shapes: 4-cell shapes (larger ones with --big)");
    let per = N * shapes.len(); let reg = per * nst;
    // the larger shapes: (name, stage, place of the table); one table of shared entries per name
    let mut big: Vec<(String, usize, usize)> = Vec::new(); let mut len = reg; let mut bigdef: Vec<(String, Vec<Vec<usize>>, Vec<u32>)> = Vec::new();
    if let Some(x) = opt("--big") { for it in x.split(',') { let (n, st) = it.split_once('@').expect("--big NAME@STAGE"); let st: usize = st.parse()?; assert!(st < nst, "--big: stage {st} of {nst}");
        if !bigdef.iter().any(|d| d.0 == n) { let (p, c) = gen(n); bigdef.push((n.to_string(), p, c)); }
        big.push((n.to_string(), st, len)); len += bigdef.iter().find(|d| d.0 == n).unwrap().2.len(); } }
    let mut w = vec![0f32; len];
    if let Some(f) = opt("--load") { let raw = std::fs::read(&f)?; assert!(raw.len() == 4 * len || raw.len() == 4 * reg, "--load: {} numbers expected (a file written with --raw), or {} (the 4-cell tables alone)", len, reg);
        for (i, c) in raw.chunks(4).enumerate() { w[i] = f32::from_le_bytes(c.try_into().unwrap()); } }
    // the tables of shared entries on the device, one after the other: the 4-cell shapes, then the larger shapes by name
    let mut can: Vec<u32> = Vec::new(); let mut canoff: Vec<u32> = Vec::new();
    for s in &shapes { canoff.push(can.len() as u32); can.extend_from_slice(&s.1); }
    let bigcan: Vec<u32> = bigdef.iter().map(|d| { let o = can.len() as u32; can.extend_from_slice(&d.2); o }).collect();
    // the entries a board reads, per stage: the larger shapes of the stage, then the 4-cell shapes (the order of tdlines)
    let mut ft: Vec<Feat> = Vec::new(); let mut fs: Vec<u32> = vec![0];
    let feat = |off: usize, can: u32, p: &Vec<usize>| { let mut c = [0u8; 6]; for (j, &x) in p.iter().enumerate() { c[j] = x as u8; } Feat { off: off as u32, can, c, n: p.len() as u8, pad: 0 } };
    for st in 0..nst {
        for (n, bst, off) in &big { if *bst != st { continue; } let k = bigdef.iter().position(|d| d.0 == *n).unwrap(); for p in &bigdef[k].1 { ft.push(feat(*off, bigcan[k], p)); } }
        for (k, s) in shapes.iter().enumerate() { for p in &s.0 { ft.push(feat(st * per + k * N, canoff[k], p)); } }
        fs.push(ft.len() as u32); }
    // the same entries per stage and band, for the band sums of --evalsums: a placement belongs to the first pair of rows
    // that holds it (rows k, k + 1 with k at most 2), else to the first pair of columns; in a band the 4-cell shapes in
    // their order, then the larger shapes of the stage (the definition of src/fasttd.rs and of rails)
    let band_of = |p: &Vec<usize>| -> usize { let (r0, r1) = (p.iter().map(|c| c >> 2).min().unwrap(), p.iter().map(|c| c >> 2).max().unwrap()); let c0 = p.iter().map(|c| c & 3).min().unwrap(); if r1 - r0 <= 1 { r0.min(2) } else { 3 + c0.min(2) } };
    let mut ftb: Vec<Feat> = Vec::new(); let mut fb: Vec<u32> = vec![0];
    for st in 0..nst { for kb in 0..6 {
        for (k, s) in shapes.iter().enumerate() { for p in &s.0 { if band_of(p) == kb { ftb.push(feat(st * per + k * N, canoff[k], p)); } } }
        for (n, bst, off) in &big { if *bst != st { continue; } let k = bigdef.iter().position(|d| d.0 == *n).unwrap(); for p in &bigdef[k].1 { if band_of(p) == kb { ftb.push(feat(*off, bigcan[k], p)); } } }
        fb.push(ftb.len() as u32); } }
    if let Some(f) = opt("--layout") { let mut o = String::from("# tdlines layout: per stage, one table of 65,536 f32 per shape, in this order. Index = e(c0) | e(c1) << 4 | e(c2) << 8 | e(c3) << 12, cell = 4 * row + column, e = exponent of the tile (0 = empty).\n");
        for (k, s) in shapes.iter().enumerate() { o += &format!("shape {} placements {} table {}\n", names[k], s.0.len(), k); for p in &s.0 { o += &p.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" "); o += "\n"; } }
        for (n, st, off) in &big { let d = bigdef.iter().find(|d| d.0 == *n).unwrap(); o += &format!("bigshape {} cells {} stage {} placements {} offset {}\n", n, d.1[0].len(), st, d.1.len(), off); for p in &d.1 { o += &p.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" "); o += "\n"; } }
        if let Some((e, l)) = &tight { o += &format!("tight {} {} {}\n", e, l.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","), nbase); }
        std::fs::write(&f, o)?; }
    // the start boards: classes of largest tile 1024 to 16384. --pool FILE: an even sample of 65,536 per class, fixed. Without it and
    // with --restart P: the trainer's own boards, 4,096 per class, taken when a game first holds a 1024, .. 16384 (as tdlines).
    let mut rng = Rng(seed ^ 0x5EED); let mut pool: Vec<u64> = vec![0; 5 * PCAP]; let mut pn = [0u32; 5];
    let pw: Vec<f32> = opt("--pstages").map_or(vec![1.0; 5], |x| x.split(',').map(|v| v.parse().unwrap()).collect()); assert!(pw.len() == 5, "--pstages: five weights");
    let fixed = if let Some(f) = opt("--pool") { let mut seen = [0u64; 5];
        for c in std::fs::read(&f)?.chunks_exact(8) { let b = u64::from_le_bytes(c.try_into().unwrap()); if b == 0 { continue; } let m = max_exp(b); if !(10..15).contains(&m) { continue; }
            let k = (m - 10) as usize; seen[k] += 1; if (pn[k] as usize) < PCAP { pool[k * PCAP + pn[k] as usize] = b; pn[k] += 1; } else { let i = rng.next() % seen[k]; if (i as usize) < PCAP { pool[k * PCAP + i as usize] = b; } } }
        println!("gputd | --pool {}: boards per class (1024 to 16384) {:?}, kept {:?}", f, seen, pn); true } else { false };
    // --restart P: the chance that a game starts from a pool board (the others start from an empty board). Default: 1 with --pool, else 0.
    let restart: f32 = opt("--restart").map_or(if fixed { 1.0 } else { 0.0 }, |x| x.parse().unwrap());
    let k: usize = opt("--inflight").map_or(16384, |x| x.parse().unwrap()); let steps: i32 = opt("--launch").map_or(32, |x| x.parse().unwrap());
    let rawout: Option<String> = opt("--rawout");   // --rawout FILE: the table also as --raw writes it (the file to --load again), next to OUT
    let rounds: u64 = opt("--rounds").map_or(1, |x| x.parse().unwrap()); let raw = flag("--raw"); let freeze: i32 = opt("--freeze").map_or(0, |x| x.parse().unwrap());
    let mut par = Par { ngames: k as i32, steps, nse: stages.len() as i32, nss: sums.len() as i32, freeze, cap: if fixed { PCAP as i32 } else { 4096 }, endat: opt("--endat").map_or(0, |x| x.parse().unwrap()), selffeed: (!fixed && restart > 0.0) as i32,
        beta: opt("--beta").map_or(1.0, |x| x.parse().unwrap()), se: [0; 8], ss: [0; 64], restart, pw: [pw[0], pw[1], pw[2], pw[3], pw[4]], ahead: 2, bands: 0, tight_e: tight.as_ref().map_or(0, |t| t.0 as i32), tight_n: if tight.is_some() { nbase as i32 } else { 0 }, tmap: { let mut m = [255u8; 64]; if let Some((_, l)) = &tight { for (j, &s) in l.iter().enumerate() { m[s] = (nbase + j) as u8; } } m } };
    for (i, &e) in stages.iter().enumerate() { par.se[i] = e as i32; } for (i, &s) in sums.iter().enumerate() { par.ss[i] = s; }
    println!("gputd | {} | {} games | seed {} | shapes {} | stages {:?} | sums {:?} | {} larger shapes | {} to {} entries per board | {} numbers | beta {} | {} games in step",
        out, games, seed, names.join(","), stages, sums, big.len(), (0..nst).map(|s| fs[s + 1] - fs[s]).min().unwrap(), (0..nst).map(|s| fs[s + 1] - fs[s]).max().unwrap(), len, par.beta, k);
    let cu = Cuda::open()?;
    let src = include_str!("../../kernels/tdshapes.cu").replace("#include \"board.cuh\"", include_str!("../../kernels/board.cuh"));
    let ks = cu.compile(&src, &["td_a", "td_b", "td_c", "ev_a", "ev_b"], &["-fmad=false"])?;
    assert!((0..nst).all(|s| fs[s + 1] - fs[s] <= 320), "more than 320 entries per board (MAXF of kernels/tdshapes.cu)");
    let t = Tables::new();
    let tl: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_left[r as usize]).collect(); let tr: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_right[r as usize]).collect();
    let (dtl, dtr, dsl, dsr) = (cu.alloc(131072)?, cu.alloc(131072)?, cu.alloc(262144)?, cu.alloc(262144)?);
    cu.upload(dtl, &tl)?; cu.upload(dtr, &tr)?; cu.upload(dsl, &t.score_left)?; cu.upload(dsr, &t.score_right)?;
    let (dw, de, da) = (cu.alloc(len * 4)?, cu.alloc(len * 4)?, cu.alloc(len * 4)?); cu.upload(dw, &w)?; cu.zero(de, len * 4)?; cu.zero(da, len * 4)?;
    let dftb = cu.alloc(ftb.len() * 16)?; cu.upload(dftb, &ftb)?; let dfb = cu.alloc(fb.len() * 4)?; cu.upload(dfb, &fb)?;
    let dft = cu.alloc(ft.len() * 16)?; cu.upload(dft, &ft)?; let dfs = cu.alloc(fs.len() * 4)?; cu.upload(dfs, &fs)?; let dcan = cu.alloc(can.len() * 4)?; cu.upload(dcan, &can)?;
    let dpool = cu.alloc(pool.len() * 8)?; cu.upload(dpool, &pool)?; let dpn = cu.alloc(5 * 4)?; cu.upload(dpn, &pn)?;
    let gs: Vec<Game> = (0..k as u64).map(|i| Game { b: 0, prev: 0, rng: seed ^ (i + 1).wrapping_mul(0x9E3779B97F4A7C15), live: 0, pad: 0, top: 0, pad2: 0 }).collect();
    let dg = cu.alloc(k * 40)?; cu.upload(dg, &gs)?; let dpar = cu.alloc(std::mem::size_of::<Par>())?; cu.upload(dpar, &[par])?;
    let ds = cu.alloc(96 * 8)?; cu.zero(ds, 96 * 8)?;
    // per game: the entries of the afterstate that learns in this step and its error; per entry: the games that hit it in this step
    let (didx, ddl, dcnt) = (cu.alloc(k * 320 * 4)?, cu.alloc(k * 4)?, cu.alloc(len * 4)?); cu.zero(dcnt, len * 4)?; cu.zero(ddl, k * 4)?;
    let earned = |ex: usize| if ex == 0 { 0.0 } else { (ex as f32 - 1.0) * (1u64 << ex) as f32 };
    let write = |w: &[f32], path: &str, raw: bool| -> anyhow::Result<()> { let mut bytes: Vec<u8> = Vec::with_capacity(4 * len);
        for st in 0..nst { let b0 = st * per; for (ks, s) in shapes.iter().enumerate() { for i in 0..N {
            let fold = if raw || ks > 0 { 0.0 } else { 0.5 * (0..4).map(|q| earned((i >> (4 * q)) & 15)).sum::<f32>() };
            bytes.extend_from_slice(&(w[b0 + ks * N + s.1[i] as usize] + fold).to_le_bytes()); } } }
        for (n, _, off) in &big { let d = bigdef.iter().find(|d| d.0 == *n).unwrap(); for i in 0..d.2.len() { bytes.extend_from_slice(&w[off + d.2[i] as usize].to_le_bytes()); } }
        std::fs::write(path, &bytes)?; Ok(()) };
    // --eval G [--ahead K] [--evalpool FILE [--evalmin E] [--evalmax E]] [--evalend E] [--evalout FILE]: the reading of tdlines
    // on the GPU after every round (and alone with GAMES = 0): G games played K = 1 or 2 new tiles ahead, from an empty board or
    // from the boards of FILE whose largest tile is between 2^evalmin and 2^evalmax (default 14, 14), spread evenly. The same
    // games as `tdlines --eval` for the same SEED, without --evalsums (the plain reading) and with it (band sums: faster). --evalend E: a game stops when a tile of 2^E is made
    // (the shares up to that tile are unchanged; the tile sums and the moves are then those at the stop).
    let eg: usize = opt("--eval").map_or(0, |x| x.parse().unwrap()); let eahead: i32 = opt("--ahead").map_or(2, |x| x.parse().unwrap()); assert!(eg == 0 || eahead == 1 || eahead == 2, "--eval on the GPU: --ahead 1 or 2");
    let epool: Vec<u64> = opt("--evalpool").map_or(Vec::new(), |f| { let (lo, hi): (u32, u32) = (opt("--evalmin").map_or(14, |x| x.parse().unwrap()), opt("--evalmax").map_or(14, |x| x.parse().unwrap()));
        std::fs::read(&f).unwrap().chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).filter(|&b| b != 0 && (lo..=hi).contains(&max_exp(b))).collect() });
    let esums = flag("--evalsums");   // the values as band sums (the numbers of tdlines --evalsums and of rails), each kept per game once read
    let eend: i32 = opt("--evalend").map_or(0, |x| x.parse().unwrap()); let evalout = opt("--evalout");
    let reading = |cu: &Cuda, ks: &Vec<g2048::cuda::Kernel>, dw: g2048::cuda::DevPtr| -> anyhow::Result<()> { let t1 = std::time::Instant::now();
        let gs: Vec<EGame> = (0..eg as u64).map(|g| { let mut rng = Rng((seed + 77) ^ (g + 1).wrapping_mul(0x9E3779B97F4A7C15)); let mut b = new_game(&mut rng);
            if !epool.is_empty() { b = epool[(g as usize * (epool.len() / eg.max(1)).max(1)) % epool.len()]; } EGame { b, rng: rng.0, live: 1, moves: 0 } }).collect();
        let mut ep = par; ep.ngames = eg as i32; ep.endat = eend; ep.ahead = eahead; ep.bands = esums as i32;
        let dcache = cu.alloc(if esums { eg << 12 << 3 } else { 8 })?; if esums { cu.zero(dcache, eg << 12 << 3)?; }
        let (deg, dm, dep, dlive) = (cu.alloc(eg * 24)?, cu.alloc(eg * 128 * 4)?, cu.alloc(std::mem::size_of::<Par>())?, cu.alloc(4)?); cu.upload(deg, &gs)?; cu.zero(dm, eg * 128 * 4)?; cu.upload(dep, &[ep])?;
        let (ga, gb) = (((eg * 128 + 255) / 256) as u32, ((eg + 255) / 256) as u32);
        loop { cu.zero(dlive, 4)?;
            for _ in 0..16 { cu.launch(&ks[3], ga, 256, 0, &mut args!(deg, dw, dft, dfs, dcan, dep, dtl, dtr, dsl, dsr, dm, dftb, dfb, dcache))?; cu.launch(&ks[4], gb, 256, 0, &mut args!(deg, dep, dtl, dtr, dsl, dsr, dm, dlive))?; }
            cu.sync()?; let mut live = [0u32; 1]; cu.download(dlive, &mut live)?; if live[0] == 0 { break; } }
        let mut out = gs.clone(); cu.download(deg, &mut out)?; cu.free(deg); cu.free(dm); cu.free(dep); cu.free(dlive); cu.free(dcache);
        let tsum = |b: u64| -> u64 { (0..16).map(|i| { let e = (b >> (4 * i)) & 15; if e == 0 { 0 } else { 1u64 << e } }).sum() };
        let r: Vec<(u32, u64, u64)> = out.iter().map(|g| (max_exp(g.b), tsum(g.b), g.moves as u64)).collect();
        let n = r.len().max(1) as f64; let share = |e: u32| 100.0 * r.iter().filter(|x| x.0 >= e).count() as f64 / n;
        let mut ts: Vec<u64> = r.iter().map(|x| x.1).collect(); ts.sort(); let q = |f: f64| ts[((ts.len() - 1) as f64 * f) as usize];
        println!("gputd | --eval {} games{}, {} tiles ahead: 2048 {:.2}%, 4096 {:.2}%, 8192 {:.2}%, 16384 {:.2}%, 32768 {:.2}% | tile sum of the last board: tenth {}, median {}, ninetieth {}, mean {:.0} | moves {:.0} | {:.0} s", eg, if epool.is_empty() { String::new() } else { format!(" from {} boards of the pool", epool.len()) }, eahead, share(11), share(12), share(13), share(14), share(15),
            q(0.1), q(0.5), q(0.9), ts.iter().sum::<u64>() as f64 / n, r.iter().map(|x| x.2).sum::<u64>() as f64 / n, t1.elapsed().as_secs_f64());
        if let Some(f) = &evalout { std::fs::write(f, r.iter().map(|x| format!("{} {} {}\n", x.0, x.1, x.2)).collect::<String>())?; }
        Ok(()) };
    if games == 0 && eg > 0 { reading(&cu, &ks, dw)?; return Ok(()); }
    let t0 = std::time::Instant::now(); let mut tot = [0u64; 96]; let grid = ((k + 255) / 256) as u32;
    let mut ttrain = 0f64;   // the time of the learning alone (the readings between the rounds are not in the rate)
    for rd in 0..rounds { let goal = (rd + 1) * games / rounds; let tr0 = std::time::Instant::now();
        while tot[0] < goal { for _ in 0..steps {
                cu.launch(&ks[0], grid, 256, 0, &mut args!(dg, dw, dft, dfs, dcan, dpar, dtl, dtr, dsl, dsr, dpool, ds, didx, ddl, dcnt, dpn))?;
                cu.launch(&ks[1], grid, 256, 0, &mut args!(dg, dw, de, da, dpar, didx, ddl, dcnt))?;
                cu.launch(&ks[2], grid, 256, 0, &mut args!(dg, dpar, didx, dcnt))?; }
            cu.sync()?;
            let mut s = [0u64; 96]; cu.download(ds, &mut s)?; cu.zero(ds, 96 * 8)?; for i in 0..96 { tot[i] += s[i]; } }
        cu.download(dw, &mut w)?; write(&w, &out, raw)?; if rounds > 1 { write(&w, &format!("{}.r{}", out, rd + 1), raw)?; }
        if let Some(f) = &rawout { write(&w, f, true)?; if rounds > 1 { write(&w, &format!("{}.r{}", f, rd + 1), true)?; } }
        ttrain += tr0.elapsed().as_secs_f64();
        if eg > 0 { reading(&cu, &ks, dw)?; }
        let el = t0.elapsed().as_secs_f64();
        println!("gputd | {:>9} games | {:>6.0} s | {:.0} moves per game | {:.2} million positions per second | {} from an empty board, {} ended by --endat | learning steps per stage so far: {:?}", tot[0], el, tot[1] as f64 / tot[0].max(1) as f64, tot[1] as f64 / ttrain / 1e6, tot[5], tot[4], &tot[16..16 + nst]); }
    Ok(())
}
