//! rollplay WEIGHTS STAGES POOL GAMES SEED R1 RMAX Z [--top K] [--zlow X] [--data FILE] [--tag TEXT]
//! The rollout player (one step of policy improvement on the 1-ply player, MATH.md Lemma 107). Pool games to the
//! death or to the 32768. At each board with two moves or more, every one of the K best moves by reward + V gets R1
//! rollouts: the afterstate plus a random tile, then the 1-ply player to the end, on the GPU. A rollout counts 1 when
//! it makes the 32768. The player leaves the 1-ply move only when another move has more wins by Z standard errors.
//! While the best other move is between ZLOW and Z, the two moves get twice their rollouts again, up to RMAX each.
//! --confirm N: at every deviation, N fresh rollouts for the 1-ply move and for the move taken. They do not change the
//! play. Their difference is an unbiased measure of the advantage of the deviation, and the sum over a game is an
//! unbiased measure of the gain of the rollout player over the 1-ply player (MATH.md Lemma 107, `perf_diff`).
//! --first: stop after the first move (a check of the rollouts against gpu_eval on the same pool).
//! --data FILE appends one record per judged afterstate: board (u64), rollouts (u32), wins (u32).
//! Third-table rules: G2048_SUMSPLIT, G2048_TIGHT (as gpu_eval). Every pool board must hold a 16384 or more.
use g2048::{args, board::*, cuda::Cuda, net::Net};
use std::{io::Write, time::Instant};

struct Cand { g: usize, a: u64, v1: f32, n: u32, w: u32 }

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let wfile = a[1].clone(); let stages: usize = a[2].parse()?;
    let games: usize = a[4].parse()?; let seed: u64 = a[5].parse()?;
    let r1: u32 = a[6].parse()?; let rmax: u32 = a[7].parse()?; let z: f64 = a[8].parse()?;
    let opt = |k: &str| a.iter().position(|x| x == k).map(|i| a[i + 1].clone());
    let top: usize = opt("--top").map_or(4, |s| s.parse().unwrap());
    let zlow: f64 = opt("--zlow").map_or(1.0, |s| s.parse().unwrap());
    let tag = opt("--tag").unwrap_or_default();
    let confirm: u32 = opt("--confirm").map_or(0, |s| s.parse().unwrap()); let first = a.iter().any(|x| x == "--first");
    let mut data = opt("--data").map(|f| std::io::BufWriter::new(std::fs::OpenOptions::new().create(true).append(true).open(f).unwrap()));
    let pool: Vec<u64> = std::fs::read(&a[3])?.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).take(games).collect();
    assert!(pool.iter().all(|&b| max_exp(b) >= 14), "every pool board must hold a 16384");
    let net = Net::load(&wfile, "8x6"); let t = Tables::new();
    assert!(net.stages == stages);
    // the GPU side: only the late tables (the largest tile never shrinks)
    let cu = Cuda::open()?;
    let src = include_str!("../../kernels/td.cu").replace("#include \"board.cuh\"", include_str!("../../kernels/board.cuh")) + include_str!("../../kernels/roll.cu");
    let pats = ["012456", "456789", "012345", "234569", "01259a", "345678", "134567", "01489a"];
    let cells: Vec<String> = pats.iter().flat_map(|p| p.chars().map(|c| c.to_digit(16).unwrap().to_string())).collect();
    let defs = [format!("-DTS=6"), format!("-DPATS={{{}}}", cells.join(",")), format!("-DNP=8"), format!("-DSTAGES={stages}")];
    let mut opts: Vec<&str> = vec!["-DREWARD=0", "-DPLY3", "-DCOHORT", "-DLATEONLY"];
    for d in &defs { opts.push(d); }
    let tight = std::env::var("G2048_TIGHT").ok().map(|k| format!("-DTIGHT={}", k.parse::<u32>().unwrap()));
    if let Some(x) = &tight { opts.push(x); }
    let sumsplit = std::env::var("G2048_SUMSPLIT").ok().map(|k| format!("-DSUMSPLIT={}", k.split(',').map(|x| x.parse::<u32>().unwrap().to_string()).collect::<Vec<_>>().join(",")));
    if let Some(x) = &sumsplit { opts.push(x); }
    let ks = cu.compile(&src, &["roll_run"], &opts)?; let k = &ks[0];
    let tl: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_left[r as usize]).collect();
    let tr: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_right[r as usize]).collect();
    let (dtl, dtr, dsl, dsr) = (cu.alloc(131072)?, cu.alloc(131072)?, cu.alloc(262144)?, cu.alloc(262144)?);
    cu.upload(dtl, &tl)?; cu.upload(dtr, &tr)?; cu.upload(dsl, &t.score_left)?; cu.upload(dsr, &t.score_right)?;
    let tab = 8usize << 24;
    assert!(net.w.len() == stages * tab && stages >= 2);
    let dw = cu.alloc((stages - 1) * tab * 4)?; cu.upload(dw, &net.w[tab..])?;
    let cap = (games * top * (rmax as usize).max(r1 as usize)).max(games * 2 * confirm as usize);
    let (db, dr, ds, dl, dm) = (cu.alloc(cap * 8)?, cu.alloc(cap * 8)?, cu.alloc(cap)?, cu.alloc(4)?, cu.alloc(8)?);
    cu.zero(dm, 8)?;
    let mut rr = Rng(seed ^ 0x5DEECE66D);
    // run the rollouts of a list of (candidate index, count): adds to n and w of each candidate
    let mut roll = |cands: &mut Vec<Cand>, jobs: &[(usize, u32)]| -> anyhow::Result<()> {
        let mut boards: Vec<u64> = Vec::new(); let mut rngs: Vec<u64> = Vec::new();
        for &(c, n) in jobs { for _ in 0..n { boards.push(spawn(cands[c].a, &mut rr)); rngs.push(rr.next()); } }
        let n = boards.len(); if n == 0 { return Ok(()); }
        assert!(n <= cap);
        cu.upload(db, &boards)?; cu.upload(dr, &rngs)?; cu.zero(ds, n)?;
        let (ni, steps) = (n as i32, 64i32); let grid = (n as u32 + 127) / 128;
        loop {
            cu.zero(dl, 4)?;
            cu.launch(k, grid, 128, 0, &mut args!(db, dr, ds, dw, steps, dtl, dtr, dsl, dsr, ni, dl, dm))?;
            cu.sync()?;
            let mut left = [0u32; 1]; cu.download(dl, &mut left)?;
            if left[0] == 0 { break; }
        }
        let mut st = vec![0u8; n]; cu.download(ds, &mut st)?;
        let mut i = 0;
        for &(c, m) in jobs { let w = st[i..i + m as usize].iter().filter(|&&s| s == 1).count() as u32; cands[c].n += m; cands[c].w += w; i += m as usize; }
        Ok(())
    };
    // z of "candidate x has a higher win rate than candidate y" (pooled two-proportion test)
    let zof = |x: &Cand, y: &Cand| -> f64 {
        let (px, py) = (x.w as f64 / x.n as f64, y.w as f64 / y.n as f64);
        let p = (x.w + y.w) as f64 / (x.n + y.n) as f64; let se = (p * (1.0 - p) * (1.0 / x.n as f64 + 1.0 / y.n as f64)).sqrt();
        if se > 0.0 { (px - py) / se } else { 0.0 }
    };
    let mut b: Vec<u64> = pool.clone(); let mut rng: Vec<Rng> = (0..games).map(|g| Rng(seed ^ ((g as u64 + 1) * 0x9E3779B97F4A7C15))).collect();
    let mut state = vec![0u8; pool.len()];   // 0 playing, 1 won, 2 dead
    let (mut moves, mut judged, mut dev, mut rolls, mut extra) = (0u64, 0u64, 0u64, 0u64, 0u64);
    let mut devgain = 0.0f64; let mut devmargin: Vec<f32> = Vec::new(); let mut p1sum = 0.0f64;
    let t0 = Instant::now(); let mut last = 0.0; let mut step = 0u64;
    let mut gsum = vec![0.0f64; pool.len()]; let (mut fpos, mut fsum, mut frolls) = (0u64, 0.0f64, 0u64); let mut first_rate = 0.0f64;
    while state.iter().any(|&s| s == 0) {
        step += 1;
        let mut cands: Vec<Cand> = Vec::new(); let mut span: Vec<(usize, usize, usize)> = Vec::new();   // (game, first cand, count)
        let mut next: Vec<Option<u64>> = vec![None; pool.len()];
        for g in 0..pool.len() {
            if state[g] != 0 { continue; }
            let mut mv: Vec<(f32, u64)> = (0..4).filter_map(|d| { let (y, r) = t.mv(b[g], d); if y == b[g] { None } else { Some((r as f32 + net.v(y), y)) } }).collect();
            if mv.is_empty() { state[g] = 2; continue; }
            if let Some(&(_, y)) = mv.iter().find(|m| max_exp(m.1) >= 15) { let _ = y; state[g] = 1; continue; }
            mv.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap());   // stable: ties keep the order of the moves
            if mv.len() == 1 { next[g] = Some(mv[0].1); continue; }
            mv.truncate(top);
            span.push((g, cands.len(), mv.len()));
            for (v, y) in mv { cands.push(Cand { g, a: y, v1: v, n: 0, w: 0 }); }
        }
        // round 1: R1 rollouts for every candidate
        let jobs: Vec<(usize, u32)> = (0..cands.len()).map(|c| (c, r1)).collect();
        roll(&mut cands, &jobs)?; rolls += jobs.iter().map(|j| j.1 as u64).sum::<u64>();
        // more rounds for the undecided boards: the 1-ply move and its best challenger double their rollouts
        let mut open: Vec<usize> = (0..span.len()).collect();
        loop {
            let mut jobs: Vec<(usize, u32)> = Vec::new(); let mut still: Vec<usize> = Vec::new();
            for &s in &open {
                let (_, c0, m) = span[s];
                let ch = (c0 + 1..c0 + m).max_by(|&x, &y| zof(&cands[x], &cands[c0]).partial_cmp(&zof(&cands[y], &cands[c0])).unwrap()).unwrap();
                let zz = zof(&cands[ch], &cands[c0]);
                if zz >= zlow && zz < z && cands[c0].n < rmax {
                    let add0 = cands[c0].n.min(rmax - cands[c0].n); let add1 = if cands[ch].n < rmax { cands[ch].n.min(rmax - cands[ch].n) } else { 0 };
                    jobs.push((c0, add0)); if add1 > 0 { jobs.push((ch, add1)); }
                    still.push(s);
                }
            }
            if jobs.is_empty() { break; }
            roll(&mut cands, &jobs)?; let e: u64 = jobs.iter().map(|j| j.1 as u64).sum(); rolls += e; extra += e;
            open = still;
        }
        let mut devs: Vec<(usize, usize)> = Vec::new();
        if step == 1 { first_rate = span.iter().map(|s| cands[s.1].w as f64 / cands[s.1].n as f64).sum::<f64>() / span.len().max(1) as f64; }
        for &(g, c0, m) in &span {
            judged += 1;
            let ch = (c0 + 1..c0 + m).max_by(|&x, &y| zof(&cands[x], &cands[c0]).partial_cmp(&zof(&cands[y], &cands[c0])).unwrap()).unwrap();
            let zz = zof(&cands[ch], &cands[c0]);
            p1sum += cands[c0].w as f64 / cands[c0].n as f64;
            if zz >= z {
                dev += 1; devgain += cands[ch].w as f64 / cands[ch].n as f64 - cands[c0].w as f64 / cands[c0].n as f64;
                devmargin.push(cands[c0].v1 - cands[ch].v1); next[g] = Some(cands[ch].a); devs.push((c0, ch));
            } else { next[g] = Some(cands[c0].a); }
        }
        if confirm > 0 && !devs.is_empty() {
            let mut fresh: Vec<Cand> = Vec::new();
            for &(c0, ch) in &devs { for c in [c0, ch] { fresh.push(Cand { g: cands[c].g, a: cands[c].a, v1: cands[c].v1, n: 0, w: 0 }); } }
            let jobs: Vec<(usize, u32)> = (0..fresh.len()).map(|c| (c, confirm)).collect();
            roll(&mut fresh, &jobs)?; frolls += jobs.len() as u64 * confirm as u64;
            for k in 0..devs.len() { let d = (fresh[2 * k + 1].w as f64 - fresh[2 * k].w as f64) / confirm as f64; gsum[fresh[2 * k].g] += d; fsum += d; if d > 0.0 { fpos += 1; } }
        }
        if first { break; }
        if let Some(f) = data.as_mut() { for c in &cands { f.write_all(&c.a.to_le_bytes())?; f.write_all(&c.n.to_le_bytes())?; f.write_all(&c.w.to_le_bytes())?; } }
        for g in 0..pool.len() { if let Some(y) = next[g] { b[g] = spawn(y, &mut rng[g]); moves += 1; let _ = cands.get(0).map(|c| c.g); } }
        let el = t0.elapsed().as_secs_f64();
        if el - last >= 60.0 {
            last = el; let (al, wn) = (state.iter().filter(|&&s| s == 0).count(), state.iter().filter(|&&s| s == 1).count());
            eprintln!("{el:.0} s, step {step}: {al} playing, {wn} won, {} dead | {judged} boards judged, {dev} deviations | {:.1} M rollouts", state.len() - al - wn, rolls as f64 / 1e6);
        }
    }
    if let Some(f) = data.as_mut() { f.flush()?; }
    let mut gm = [0u64; 1]; cu.download(dm, &mut gm)?;
    let n = pool.len() as f64; let p = state.iter().filter(|&&s| s == 1).count() as f64 / n;
    devmargin.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let q = |f: f64| if devmargin.is_empty() { 0.0 } else { devmargin[((devmargin.len() - 1) as f64 * f) as usize] };
    if first { println!("rollplay {tag} | first move only | {} boards | rollout rate of the 1-ply move {:.2}% ({} rollouts per board)", pool.len(), 100.0 * first_rate, r1); return Ok(()); }
    let gm_ = gsum.iter().sum::<f64>() / n; let gse = (gsum.iter().map(|x| (x - gm_) * (x - gm_)).sum::<f64>() / (n - 1.0).max(1.0) / n).sqrt();
    let conf = if confirm > 0 { format!(" | fresh rollouts at the deviations ({confirm} per move, {:.1} M): mean advantage {:.4}, positive at {:.0}% | measured gain over the 1-ply player {:.2} +- {:.2} points per game", frolls as f64 / 1e6, fsum / dev.max(1) as f64, 100.0 * fpos as f64 / dev.max(1) as f64, 100.0 * gm_, 100.0 * gse) } else { String::new() };
    println!("rollplay {tag} | {} | {} | {} pool games, seed {seed} | R1 {r1}, RMAX {rmax}, Z {z}, ZLOW {zlow}, top {top} | 32768 {:.2}% +- {:.2} | {moves} moves, {judged} judged, {dev} deviations ({:.2}% of the judged), mean rollout gain at a deviation {:.3}, 1-ply margin at a deviation: median {:.0}, 90th {:.0} | mean rollout rate of the 1-ply move {:.3} | {:.1} M rollouts ({:.1}% in the extra rounds), {:.0} M rollout moves | {:.0} s{conf}",
        wfile.rsplit('/').next().unwrap(), a[3].rsplit('/').next().unwrap(), pool.len(), 100.0 * p, 100.0 * (p * (1.0 - p) / n).sqrt(),
        100.0 * dev as f64 / judged.max(1) as f64, devgain / dev.max(1) as f64, q(0.5), q(0.9), p1sum / judged.max(1) as f64,
        rolls as f64 / 1e6, 100.0 * extra as f64 / rolls.max(1) as f64, gm[0] as f64 / 1e6, t0.elapsed().as_secs_f64());
    Ok(())
}
