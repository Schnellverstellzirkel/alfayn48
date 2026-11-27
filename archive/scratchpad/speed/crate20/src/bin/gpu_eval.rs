//! Play whole games on the GPU with the training kernel and count the outcomes. No learning, nothing is saved.
//! Every game slot plays one game and then stays idle (a cohort), so the counts are not biased toward short games.
//! Usage: gpu_eval WEIGHTS STAGES PLY GAMES [--pool FILE] [--makepool FILE] [--stopwin] [--seed S] [--tag TEXT]
//!   PLY = 1, 2 or 3: player moves looked ahead, in every stage (same convention as `eval` and `hybrid`: 1 = r + V,
//!   2 = one spawn and one more move below the afterstate (kernel `b1`), 3 = two of each (kernel `b2`))
//!   --pool FILE     every game starts from a board of FILE (u64 boards, used in order) instead of an empty board
//!   --makepool FILE write the boards on which the games first made a 16384 (the kernel's pool, 65536 boards)
//!   --stopwin       a game stops when it makes a 32768 (faster when only the 32768 rate is wanted)
//! The result line goes to stdout, progress to stderr. Network: G2048_NET (default 8x6).
use g2048::{args, board::*, cuda::Cuda};
use std::time::Instant;

#[repr(C)] #[derive(Clone, Copy)]
struct Game { b: u64, prev: u64, rng: u64, score: u32, flags: u32 }

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let wfile = a[1].clone();
    let stages: usize = a[2].parse()?;
    let ply: u32 = a[3].parse()?;
    let n: usize = a[4].parse()?;
    let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    let (pool_in, pool_out, tag) = (opt("--pool"), opt("--makepool"), opt("--tag").unwrap_or_default());
    let stopwin = a.iter().any(|x| x == "--stopwin");
    let seed: u64 = opt("--seed").map(|s| s.parse().unwrap()).unwrap_or(424242);
    assert!((1..=3).contains(&ply));
    let cu = Cuda::open()?;
    let src = include_str!("../../kernels/td.cu").replace("#include \"board.cuh\"", include_str!("../../kernels/board.cuh"));
    let net = std::env::var("G2048_NET").unwrap_or("8x6".into());
    let pats: &[&str] = if net == "8x6" { &["012456", "456789", "012345", "234569", "01259a", "345678", "134567", "01489a"] }
                        else { &["012345", "456789", "012456", "45689a"] };
    let (ts, np) = (pats[0].len(), pats.len());
    let cells: Vec<String> = pats.iter().flat_map(|p| p.chars().map(|c| c.to_digit(16).unwrap().to_string())).collect();
    let defs = [format!("-DTS={ts}"), format!("-DPATS={{{}}}", cells.join(",")), format!("-DNP={np}"), format!("-DSTAGES={stages}")];
    let mut opts: Vec<&str> = vec!["-DREWARD=0", "-DPLY3", "-DCOHORT"];
    for d in &defs { opts.push(d); }
    if stopwin { opts.push("-DSTOPWIN"); }
    // --poolstage: --makepool writes the boards that first hold a 16384 and an 8192 (entry of the third stage)
    if a.iter().any(|x| x == "--poolstage") { opts.push("-DPOOLSTAGE"); }
    // G2048_TIGHT=K (with 3 stages): the third table is for boards with a 16384 and at most K empty cells (kernels/td.cu `TIGHT`)
    let tight = std::env::var("G2048_TIGHT").ok().map(|k| format!("-DTIGHT={}", k.parse::<u32>().unwrap()));
    if let Some(t) = &tight { opts.push(t); }
    // G2048_SUMSPLIT=S: with 3 stages the third table takes the boards with a 16384, no 32768 and a tile sum of S or more.
    // G2048_POOLSUM=S: the restart pool takes a board when its tile sum first reaches S (largest tile 16384).
    let sumsplit = std::env::var("G2048_SUMSPLIT").ok().map(|k| format!("-DSUMSPLIT={}", k.split(',').map(|x| x.parse::<u32>().unwrap().to_string()).collect::<Vec<_>>().join(",")));
    if let Some(t) = &sumsplit { opts.push(t); }
    // Late-only loading: with 3 stages and a pool whose boards all hold a 16384 or more, no board of the run reads the
    // first table (the largest tile never shrinks). Only the two late tables go to the GPU: 1024 MiB in place of 1536.
    // G2048_TMAP=o_0,...,o_n,t_0,...,t_n: any layout of the late tables (kernels/td.cu `TMAP`)
    let tmapv: Vec<usize> = std::env::var("G2048_TMAP").ok().map(|s| s.split(',').map(|x| x.parse().expect("G2048_TMAP")).collect()).unwrap_or_default();
    let tmapdef = format!("-DTMAP={}", tmapv.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","));
    if !tmapv.is_empty() {
        let n = std::env::var("G2048_SUMSPLIT").map_or(0, |s| s.split(',').count());
        assert_eq!(tmapv.len(), 2 * (n + 1), "G2048_TMAP needs two entries per band");
        assert!(tmapv.iter().all(|&t| t >= 1 && t < stages) && tmapv.iter().max() == Some(&(stages - 1)), "G2048_TMAP does not match the number of stages");
        opts.push(&tmapdef);
    }
    if tmapv.is_empty() && stages >= 3 && (tight.is_some() || sumsplit.is_some()) {
        let n = std::env::var("G2048_SUMSPLIT").map_or(0, |s| s.split(',').count());
        assert_eq!(stages, 2 + n + tight.is_some() as usize, "the number of stages does not match G2048_SUMSPLIT and G2048_TIGHT");
    }
    let lateonly = stages >= 3 && pool_out.is_none() && pool_in.as_ref().map_or(false, |pf| std::fs::read(pf).map_or(false, |pb|
        pb.chunks(8).all(|c| { let b = u64::from_le_bytes(c.try_into().unwrap()); (0..16).any(|i| (b >> (4 * i)) & 0xF >= 14) })));
    if lateonly { opts.push("-DLATEONLY"); }
    let poolsum = std::env::var("G2048_POOLSUM").ok().map(|k| format!("-DPOOLSUM={}", k.parse::<u32>().unwrap()));
    if let Some(t) = &poolsum { opts.push(t); }
    // --deathv X: a dead board inside the search is worth X instead of 0. --wink K: an afterstate with a 32768 is worth K and ends the game.
    let dv = opt("--deathv").map(|x| format!("-DDEATHV=({:?}f)", x.parse::<f32>().unwrap()));
    if let Some(d) = &dv { opts.push(d); }
    let wk = opt("--wink").map(|x| format!("-DWINK=({:?}f)", x.parse::<f32>().unwrap()));
    if let Some(d) = &wk { opts.push(d); }
    // --advt T: the game is 1-ply, and in the last stage it takes the 2-ply move where the search prefers it by more
    // than T points (kernels/td.cu RANK_ACT). PLY must be 1. T = 0 is the 2-ply player of the last stage.
    let advt = opt("--advt").map(|x| x.parse::<f32>().unwrap());
    let advdefs: Vec<String> = advt.map(|t| vec!["-DRANK".to_string(), "-DRANK_UP=0.f".into(), "-DRANK_DOWN=0.f".into(), format!("-DRANK_T={:?}f", t), "-DRANK_CAP=1e30f".into(), "-DRANK_ACT=1.f".into()]).unwrap_or_default();
    if advt.is_some() { assert!(ply == 1); for d in &advdefs { opts.push(d); } }
    // G2048_CDEF=-DA=1,-DB: extra compiler options (for example -DBATCH). G2048_BLOCK and G2048_SHARED: threads per
    // block and shared memory asked per block, as in train_gpu (they set how many games are in flight at once).
    let cdef: Vec<String> = std::env::var("G2048_CDEF").ok().map(|s| s.split(',').map(|x| x.to_string()).collect()).unwrap_or_default();
    for c in &cdef { opts.push(c); }
    let blk: u32 = std::env::var("G2048_BLOCK").ok().map(|s| s.parse().unwrap()).unwrap_or(128);
    let shm: u32 = std::env::var("G2048_SHARED").ok().map(|s| s.parse().unwrap()).unwrap_or(0);
    let ks = cu.compile(&src, &["td_run", "fill"], &opts)?;
    eprintln!("regs/spill {:?} block {blk} shared {shm} options {cdef:?}", cu.regs(&ks[0]));
    let k = &ks[0];
    let t = Tables::new();
    let tl: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_left[r as usize]).collect();
    let tr: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_right[r as usize]).collect();
    let (dtl, dtr, dsl, dsr) = (cu.alloc(131072)?, cu.alloc(131072)?, cu.alloc(262144)?, cu.alloc(262144)?);
    cu.upload(dtl, &tl)?; cu.upload(dtr, &tr)?; cu.upload(dsl, &t.score_left)?; cu.upload(dsr, &t.score_right)?;
    let wlen = stages * np * 16usize.pow(ts as u32);
    // one buffer: the file is read straight into the f32 vector (a 5.9 GB file used to need 11.8 GB here)
    let mut fh = std::fs::File::open(&wfile)?;
    let flen = fh.metadata()?.len() as usize / 4;
    let mut w: Vec<f32> = vec![0f32; flen];
    { use std::io::Read as _; fh.read_exact(unsafe { std::slice::from_raw_parts_mut(w.as_mut_ptr() as *mut u8, flen * 4) })?; }
    drop(fh);
    assert!(w.len() >= wlen || stages == 1 || w.len() == wlen / stages, "weight file too short for {stages} stages");
    while w.len() < wlen { let c = w[..np << (4 * ts)].to_vec(); w.extend_from_slice(&c); }
    w.truncate(wlen);
    if lateonly { w.drain(..wlen / stages); }
    let dw = cu.alloc(w.len() * 4)?; cu.upload(dw, &w)?; drop(w);
    // the games: from an empty board, or from the boards of a pool file (flags 3 = restarted, never pushed to a pool)
    let mut rng = Rng(seed);
    let games: Vec<Game> = if let Some(pf) = &pool_in {
        let pb = std::fs::read(pf)?;
        let pool: Vec<u64> = pb.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        (0..n).map(|i| Game { b: pool[i % pool.len()], prev: 0, rng: (i as u64 + seed) * 0x9E3779B97F4A7C15 + 99, score: 0, flags: 3 }).collect()
    } else {
        (0..n).map(|i| Game { b: new_game(&mut rng), prev: 0, rng: (i as u64 + seed) * 0x9E3779B97F4A7C15 + 99, score: 0, flags: 0 }).collect()
    };
    let dg = cu.alloc(n * 32)?; cu.upload(dg, &games)?;
    let ds = cu.alloc(28 * 8)?; cu.zero(ds, 28 * 8)?;
    let pool_size: i32 = if pool_out.is_some() { 65536 } else { 0 };
    let dpool = cu.alloc(65536 * 8)?; let dpn = cu.alloc(4)?; cu.zero(dpn, 4)?;
    let (de, da) = (cu.alloc(8)?, cu.alloc(8)?);
    let (ni, steps, alpha, restart_p, pool_exp, alpha2_mult) = (n as i32, 64i32, 0.0f32, 0.0f32, 14i32, 1.0f32);
    let learn: i32 = match ply { 1 => if advt.is_some() { 32 } else { 0 }, 2 => 4, _ => 12 };
    let grid = (n as u32 + blk - 1) / blk;
    let t0 = Instant::now();
    let mut s = [0u64; 28];
    let mut last = 0.0;
    loop {
        cu.launch(k, grid, blk, shm, &mut args!(dg, dw, ds, steps, alpha, dtl, dtr, dsl, dsr, ni, learn, dpool, dpn, pool_size, restart_p, pool_exp, alpha2_mult, de, da))?;
        cu.sync()?;
        cu.download(ds, &mut s)?;
        let done = (s[0] + s[19]) as usize;
        let el = t0.elapsed().as_secs_f64();
        if el - last >= 30.0 { eprintln!("{el:.0} s: {done} of {n} games done, {:.1} M moves", s[18] as f64 / 1e6); last = el; }
        if done >= n { break; }
    }
    let el = t0.elapsed().as_secs_f64();
    let pct = |x: u64, y: u64| 100.0 * x as f64 / y.max(1) as f64;
    let se = |x: u64, y: u64| { let p = x as f64 / y.max(1) as f64; 100.0 * (p * (1.0 - p) / y.max(1) as f64).sqrt() };
    let head = format!("gpu_eval {tag} | {wfile} | {stages} stage(s) | {ply}-ply | {}{}", if let Some(p) = &pool_in { format!("from {p}") } else { "from an empty board".into() }, if stopwin || wk.is_some() { " | stops at 32768" } else { "" });
    let head = format!("{head}{}", advt.map(|t| format!(" | 2-ply move where adv > {t}: {:.2}% of the moves (the moves differ on {:.2}%)", pct(s[27], s[18]), pct(s[23], s[18]))).unwrap_or_default());
    let head = format!("{head}{}{}", opt("--deathv").map(|x| format!(" | dead board worth {x}")).unwrap_or_default(), opt("--wink").map(|x| format!(" | win worth {x}")).unwrap_or_default());
    if pool_in.is_some() {
        println!("{head} | {} games | 32768 {:.2}% +- {:.2} | {:.1} M moves | {el:.0} s", s[19], pct(s[20], s[19]), se(s[20], s[19]), s[18] as f64 / 1e6);
    } else {
        let h = |e: usize| s[2 + e..18].iter().sum::<u64>();
        println!("{head} | {} games | score {:.0} | 8192 {:.2}% | 16384 {:.2}% | 32768 {:.2}% +- {:.2} | {:.1} M moves | {el:.0} s",
                 s[0], s[1] as f64 / s[0].max(1) as f64, pct(h(13), s[0]), pct(h(14), s[0]), pct(h(15), s[0]), se(h(15), s[0]), s[18] as f64 / 1e6);
    }
    if let Some(pf) = &pool_out {
        let mut pn = [0u32; 1]; cu.download(dpn, &mut pn)?;
        let mut pool = vec![0u64; 65536]; cu.download(dpool, &mut pool)?;
        let m = (pn[0] as usize).min(65536);
        let bytes: Vec<u8> = pool[..m].iter().flat_map(|x| x.to_le_bytes()).collect();
        std::fs::write(pf, bytes)?;
        eprintln!("pool: {} boards pushed, {m} written to {pf}", pn[0]);
    }
    Ok(())
}
