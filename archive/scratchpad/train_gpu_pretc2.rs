//! TD(0) n-tuple training on the GPU. Usage: train_gpu NAME SECONDS [games] [alpha] [atomic 0/1] [steps/launch]
//! Writes runs/NAME.csv (one row per ~5 s window) and weights/NAME.bin.
use g2048::{args, board::*, cuda::Cuda};
use std::io::Write;
use std::time::Instant;

#[repr(C)] #[derive(Clone, Copy)]
struct Game { b: u64, prev: u64, rng: u64, score: u32, flags: u32 }

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let name = a[1].clone();
    let secs: f64 = a[2].parse()?;
    let n: usize = a.get(3).map(|s| s.parse().unwrap()).unwrap_or(65536);
    let alpha: f32 = a.get(4).map(|s| s.parse().unwrap()).unwrap_or(0.0025);
    let atomic = a.get(5).map(|s| s == "1").unwrap_or(false);
    let steps: i32 = a.get(6).map(|s| s.parse().unwrap()).unwrap_or(64);
    let cu = Cuda::open()?;
    let src = include_str!("../../kernels/td.cu").replace("#include \"board.cuh\"", include_str!("../../kernels/board.cuh"));
    let reward: u32 = a.get(7).map(|s| s.parse().unwrap()).unwrap_or(0);
    let rdef = format!("-DREWARD={reward}");
    let mut opts: Vec<&str> = if atomic { vec!["-DATOMIC"] } else { vec![] };
    opts.push(&rdef);
    // network: G2048_NET=4x6 (default) or 8x6 (TDL2048 patterns, hex cell labels row-major)
    let net = std::env::var("G2048_NET").unwrap_or("4x6".into());
    let pats: &[&str] = if net == "8x6" { &["012456", "456789", "012345", "234569", "01259a", "345678", "134567", "01489a"] }
                        else if net == "4x7" { &["0123456", "456789a", "0124568", "45689ad"] }
                        else { &["012345", "456789", "012456", "45689a"] };
    let ts = pats[0].len();
    let tsdef = format!("-DTS={ts}");
    opts.push(&tsdef);
    let np = pats.len();
    let cells: Vec<String> = pats.iter().flat_map(|p| p.chars().map(|c| c.to_digit(16).unwrap().to_string())).collect();
    let pdef = format!("-DPATS={{{}}}", cells.join(","));
    let npdef = format!("-DNP={np}");
    opts.push(&pdef); opts.push(&npdef);
    let maxr = std::env::var("G2048_MAXREG").ok().map(|r| format!("-maxrregcount={r}"));
    if let Some(m) = &maxr { opts.push(m); }
    // optimistic initialization: G2048_OI = initial value of a position (split over the 8*np features)
    let oi: f32 = std::env::var("G2048_OI").ok().map(|s| s.parse().unwrap()).unwrap_or(0.0);
    let stages: usize = std::env::var("G2048_STAGES").ok().map(|s| s.parse().unwrap()).unwrap_or(1);
    let alpha2_mult: f32 = std::env::var("G2048_ALPHA2").ok().map(|s| s.parse::<f32>().unwrap() / alpha).unwrap_or(1.0);
    let sdef = format!("-DSTAGES={stages}");
    opts.push(&sdef);
    let tc = std::env::var("G2048_TC").is_ok();
    // G2048_W64: double-precision weights on the GPU (saved as float32); see the comment in kernels/td.cu
    let w64 = std::env::var("G2048_W64").is_ok();
    if w64 { opts.push("-DW64"); }
    if tc { opts.push("-DTC"); }
    // G2048_DOUBLE: double learning with two copies of the weights (MATH.md Lemma 12); saves their average
    let dbl = std::env::var("G2048_DOUBLE").is_ok();
    assert!(!(dbl && tc), "G2048_DOUBLE does not support TC");
    let wlen0 = std::env::var("G2048_STAGES").ok().map(|s| s.parse::<usize>().unwrap()).unwrap_or(1) * pats.len() * 16usize.pow(ts as u32);
    let wdef = format!("-DWLEN={wlen0}ULL");
    if dbl { opts.push("-DDOUBLE"); opts.push(&wdef); }
    let ks = cu.compile(&src, &["td_run", "fill"], &opts)?;
    let k = &ks[0];
    println!("net {net} oi {oi} regs/spill {:?}  games {n} alpha {alpha} atomic {atomic}", cu.regs(k));
    let t = Tables::new();
    let tl: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_left[r as usize]).collect();
    let tr: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_right[r as usize]).collect();
    let (dtl, dtr, dsl, dsr) = (cu.alloc(131072)?, cu.alloc(131072)?, cu.alloc(262144)?, cu.alloc(262144)?);
    cu.upload(dtl, &tl)?; cu.upload(dtr, &tr)?; cu.upload(dsl, &t.score_left)?; cu.upload(dsr, &t.score_right)?;
    let wlen = stages * np * 16usize.pow(ts as u32);
    let copies = if dbl { 2 } else { 1 };
    let dw = cu.alloc(copies * wlen * if w64 { 8 } else { 4 })?;
    let wpath = format!("weights/{name}.bin");
    if let Ok(bytes) = std::fs::read(&wpath) {
        let mut w: Vec<f32> = bytes.chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
        // a single-stage file starts every stage from the same weights
        while w.len() < wlen { let c = w[..np << (4 * ts)].to_vec(); w.extend_from_slice(&c); }
        w.truncate(wlen); if dbl { let c = w.clone(); w.extend_from_slice(&c); }
        if w64 { let w8: Vec<f64> = w.iter().map(|&x| x as f64).collect(); cu.upload(dw, &w8)?; } else { cu.upload(dw, &w)?; }
        println!("resumed {wpath} ({} stage(s), alpha2 x{alpha2_mult})", stages);
    } else {
        let v = oi / (8 * np) as f32; let nn = (copies * wlen) as u64; let v8 = v as f64;
        if w64 { cu.launch(&ks[1], ((copies * wlen + 255) / 256) as u32, 256, 0, &mut args!(dw, v8, nn))?; }
        else { cu.launch(&ks[1], ((copies * wlen + 255) / 256) as u32, 256, 0, &mut args!(dw, v, nn))?; }
        cu.sync()?;
    }
    let mut rng = Rng(12345);
    let games: Vec<Game> = (0..n).map(|i| Game { b: new_game(&mut rng), prev: 0, rng: i as u64 * 0x9E3779B97F4A7C15 + 99, score: 0, flags: 0 }).collect();
    let dg = cu.alloc(n * 32)?; cu.upload(dg, &games)?;
    let ds = cu.alloc(21 * 8)?; cu.zero(ds, 21 * 8)?;
    // late-game restart pool: G2048_RESTART = probability that a new game starts from a pooled board,
    // G2048_POOLEXP = tile exponent that puts a board into the pool (14 = 16384)
    let restart_p: f32 = std::env::var("G2048_RESTART").ok().map(|s| s.parse().unwrap()).unwrap_or(0.0);
    let pool_exp: i32 = std::env::var("G2048_POOLEXP").ok().map(|s| s.parse().unwrap()).unwrap_or(14);
    let pool_size: i32 = if restart_p > 0.0 { 65536 } else { 0 };
    // TC accumulators (error sum E, absolute error sum A), one per weight
    let ws = if w64 { 8 } else { 4 };
    let (de, da) = if tc { (cu.alloc(wlen * ws)?, cu.alloc(wlen * ws)?) } else { (cu.alloc(8)?, cu.alloc(8)?) };
    if tc { cu.zero(de, wlen * ws)?; cu.zero(da, wlen * ws)?; }
    let dpool = cu.alloc(65536 * 8)?; let dpn = cu.alloc(4)?; cu.zero(dpn, 4)?;
    std::fs::create_dir_all("runs")?; std::fs::create_dir_all("weights")?;
    let mut csv = std::fs::OpenOptions::new().create(true).append(true).open(format!("runs/{name}.csv"))?;
    writeln!(csv, "secs,moves,games,avg_score,p2048,p4096,p8192,p16384,p32768,mmoves_s,restarted,restarted_32768")?;
    let ni = n as i32; let learn = 1i32;
    let grid = (n as u32 + 127) / 128;
    let t0 = Instant::now();
    let (mut total, mut last) = (0u64, 0.0f64);
    let mut last_save = 0.0;
    // snapshots of the weights at these times (s), for showing how play changes over training
    let mut snaps: Vec<f64> = std::env::var("G2048_SNAP").unwrap_or_default().split(',').filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect();
    // G2048_DUMP=dir: after every launch, write each game's biggest tile (u8 exponent) for the mosaic film
    let dump = std::env::var("G2048_DUMP").ok();
    if let Some(d) = &dump { std::fs::create_dir_all(d)?; }
    let mut dump_i = 0usize;
    let mut dump_log = String::new();
    let mut host_games = vec![Game { b: 0, prev: 0, rng: 0, score: 0, flags: 0 }; n];
    // G2048_MAXGAMES: stop (and save) once this many games have finished in this run, for episode-based schedules
    let max_games: u64 = std::env::var("G2048_MAXGAMES").ok().map(|s| s.parse().unwrap()).unwrap_or(u64::MAX);
    let mut games_done = 0u64;
    while t0.elapsed().as_secs_f64() < secs && games_done < max_games {
        if let Some(d) = &dump {
            cu.download(dg, &mut host_games)?;
            let mx: Vec<u8> = host_games.iter().map(|g| max_exp(g.b) as u8).collect();
            std::fs::write(format!("{d}/f{dump_i:05}.bin"), &mx)?;
            // whole boards of the top-left 32x32 games of the 256x256 mosaic (row-major), for the zoom
            let mut bb: Vec<u8> = Vec::with_capacity(32 * 32 * 8);
            for r in 0..32 { for c in 0..32 { bb.extend_from_slice(&host_games[r * 256 + c].b.to_le_bytes()); } }
            std::fs::write(format!("{d}/b{dump_i:05}.bin"), &bb)?;
            dump_log += &format!("{} {:.3}\n", dump_i, t0.elapsed().as_secs_f64());
            dump_i += 1;
            std::fs::write(format!("{d}/times.txt"), &dump_log)?;
        }
        cu.launch(k, grid, 128, 0, &mut args!(dg, dw, ds, steps, alpha, dtl, dtr, dsl, dsr, ni, learn, dpool, dpn, pool_size, restart_p, pool_exp, alpha2_mult, de, da))?;
        cu.sync()?;
        let el = t0.elapsed().as_secs_f64();
        if el - last >= 5.0 {
            let mut s = [0u64; 21]; cu.download(ds, &mut s)?; cu.zero(ds, 21 * 8)?;
            total += s[18]; games_done += s[0];
            let g = s[0].max(1) as f64;
            let p = |e: usize| s[2 + e..18].iter().sum::<u64>() as f64 / g * 100.0;
            let line = format!("{:.0},{},{},{:.0},{:.2},{:.2},{:.2},{:.3},{:.4},{:.1},{},{}", el, total, s[0], s[1] as f64 / g,
                               p(11), p(12), p(13), p(14), p(15), s[18] as f64 / (el - last) / 1e6, s[19], s[20]);
            println!("{line}"); writeln!(csv, "{line}")?;
            last = el;
            if el - last_save > 600.0 { save(&cu, dw, wlen, w64, dbl, &wpath)?; last_save = el; }
            if let Some(&t) = snaps.first() { if el >= t { save(&cu, dw, wlen, w64, dbl, &format!("weights/{name}_t{t:.0}.bin"))?; snaps.remove(0); } }
        }
    }
    save(&cu, dw, wlen, w64, dbl, &wpath)?;
    Ok(())
}

fn save(cu: &Cuda, dw: u64, wlen: usize, w64: bool, dbl: bool, path: &str) -> anyhow::Result<()> {
    let m = if dbl { 2 } else { 1 };
    let all: Vec<f64> = if w64 { let mut w8 = vec![0f64; m * wlen]; cu.download(dw, &mut w8)?; w8 }
                        else { let mut w = vec![0f32; m * wlen]; cu.download(dw, &mut w)?; w.iter().map(|&x| x as f64).collect() };
    // with double learning the saved network is the average of the two copies
    let w: Vec<f32> = (0..wlen).map(|i| if dbl { (0.5 * (all[i] + all[wlen + i])) as f32 } else { all[i] as f32 }).collect();
    let bytes: Vec<u8> = w.iter().flat_map(|x| x.to_le_bytes()).collect();
    std::fs::write(format!("{path}.tmp"), bytes)?; std::fs::rename(format!("{path}.tmp"), path)?;
    Ok(())
}
