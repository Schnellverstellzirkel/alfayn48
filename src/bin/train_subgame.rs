//! train_subgame: 100% GPU-Native Zero-Collision Base-B Anonymous-Wall Logistic P(win) Trainer!
//! Usage: train_subgame POOL OUT_F16 BASE GOAL_EXP ITERS LR LAMBDA USE_2PLY [INIT_F16]
use g2048::{args, board::*, cuda::Cuda};
use std::io::Write;
use std::time::Instant;

fn f32_to_f16_bits(x: f32) -> u16 {
    let bits = x.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let mant = bits & 0x7FFFFF;
    if exp == 255 { return sign | 0x7C00 | if mant != 0 { 1 } else { 0 }; }
    let e = exp - 127 + 15;
    if e >= 31 { return sign | 0x7BFF; }
    if e <= 0 { return sign; }
    sign | ((e as u16) << 10) | ((mant >> 13) as u16)
}

fn f16_bits_to_f32(h: u16) -> f32 {
    let sign = ((h as u32) & 0x8000) << 16;
    let exp = ((h >> 10) & 0x1F) as i32;
    let mant = (h & 0x03FF) as u32;
    if exp == 0 {
        if mant == 0 { return f32::from_bits(sign); }
        let mut m = mant;
        let mut e = -14;
        while (m & 0x0400) == 0 { m <<= 1; e -= 1; }
        m &= 0x03FF;
        return f32::from_bits(sign | (((e + 127) as u32) << 23) | (m << 13));
    }
    if exp == 31 {
        return f32::from_bits(sign | 0x7F800000 | (mant << 13));
    }
    f32::from_bits(sign | (((exp - 15 + 127) as u32) << 23) | (mant << 13))
}

fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 9 {
        eprintln!("Usage: train_subgame POOL OUT_F16 BASE GOAL_EXP ITERS LR LAMBDA USE_2PLY [INIT_F16]");
        std::process::exit(1);
    }
    let pool_path = &a[1];
    let out_path = &a[2];
    let base: usize = a[3].parse()?;
    let goal_exp: usize = a[4].parse()?;
    let iters: usize = a[5].parse()?;
    let lr0: f32 = a[6].parse()?;
    let lambda: f32 = a[7].parse()?;
    let use_2ply: i32 = a[8].parse()?;
    let init_path = a.get(9);

    let raw = std::fs::read(pool_path)?;
    let all_boards: Vec<u64> = raw
        .chunks_exact(8)
        .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
        .filter(|&b| b != 0)
        .collect();
    let n_all = all_boards.len();
    let n_train = (n_all * 4) / 5;
    let n_val = n_all - n_train;
    let train_boards = &all_boards[..n_train];
    let val_boards = &all_boards[n_train..];

    let tsize = base.pow(6);
    let n_weights = 8 * tsize;
    println!(
        "train_subgame: pool={} ({} train / {} val) | BASE={} (8x{}^{} = {} weights, {:.2} MB FP16) | GOAL=2^{} | iters={} lr={} lam={} 2ply={}",
        pool_path, n_train, n_val, base, base, 6, n_weights, (n_weights * 2) as f64 / 1e6, goal_exp, iters, lr0, lambda, use_2ply
    );

    let cu = Cuda::open()?;
    let src = include_str!("../../kernels/subgame_pwin.cu")
        .replace("#include \"board.cuh\"", include_str!("../../kernels/board.cuh"));
    let bdef = format!("-DBASE={base}");
    let gdef = format!("-DGOAL_EXP={goal_exp}");
    let ks = cu.compile(&src, &["train_episodes", "eval_pool"], &[&bdef, &gdef])?;
    let (k_train, k_eval) = (&ks[0], &ks[1]);

    let tb = Tables::new();
    let d_tl = cu.alloc(65536 * 2)?;
    let d_tr = cu.alloc(65536 * 2)?;
    cu.upload(d_tl, &tb.row_left)?;
    cu.upload(d_tr, &tb.row_right)?;

    let d_w = cu.alloc(n_weights * 4)?;
    if let Some(ip) = init_path {
        let ib = std::fs::read(ip)?;
        assert_eq!(ib.len(), n_weights * 2, "INIT_F16 size mismatch");
        let wf: Vec<f32> = ib.chunks_exact(2).map(|c| f16_bits_to_f32(u16::from_le_bytes([c[0], c[1]]))).collect();
        cu.upload(d_w, &wf)?;
        println!("Loaded initial weights from {ip}");
    } else {
        let zeros = vec![0.0f32; n_weights];
        cu.upload(d_w, &zeros)?;
    }

    let d_train_pool = cu.alloc(train_boards.len() * 8)?;
    cu.upload(d_train_pool, train_boards)?;
    let d_val_pool = cu.alloc(val_boards.len() * 8)?;
    cu.upload(d_val_pool, val_boards)?;

    let n_envs: usize = 1024;
    let max_steps: usize = 1024;
    let d_traj_b = cu.alloc(n_envs * max_steps * 8)?;
    let d_traj_p = cu.alloc(n_envs * max_steps * 4)?;
    let d_traj_sc = cu.alloc(n_envs * max_steps * 2)?;

    let rngs: Vec<u64> = (0..n_envs)
        .map(|i| 0x123456789abcdef0u64 ^ ((i as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15)))
        .collect();
    let d_rngs = cu.alloc(n_envs * 8)?;
    cu.upload(d_rngs, &rngs)?;

    let d_stats = cu.alloc(8)?;
    let zero_st = [0i32; 2];
    let t0 = Instant::now();
    let eval_every = (iters / 10).max(1);

    let mut total_ep = 0usize;
    let mut total_mv = 0u64;
    let mut shape_w: f32 = if init_path.is_none() { 0.8 } else { 0.0 };

    for it in 1..=iters {
        let frac = (it - 1) as f32 / (iters as f32);
        // Cosine decay LR & epsilon
        let lr = lr0 * 0.5 * (1.0 + (std::f32::consts::PI * frac).cos()).max(0.05);
        let eps = 0.015f32 * (1.0 - frac).max(0.0);

        cu.upload(d_stats, &zero_st)?;
        let n_pool_i = n_train as i32;
        let max_steps_i = max_steps as i32;
        let n_envs_i = n_envs as i32;
        let mut p = args!(d_w, d_train_pool, n_pool_i, d_tl, d_tr, d_traj_b, d_traj_p, d_traj_sc, max_steps_i, d_rngs, n_envs_i, use_2ply, lr, lambda, eps, shape_w, d_stats);
        cu.launch(k_train, (n_envs as u32 + 127) / 128, 128, 0, &mut p)?;
        cu.sync()?;

        let mut st = [0i32; 2];
        cu.download(d_stats, &mut st)?;
        total_ep += n_envs;
        total_mv += st[1] as u64;
        let train_wr = st[0] as f32 / n_envs as f32;
        if shape_w > 0.0 && train_wr >= 0.10 {
            shape_w = (shape_w * 0.92).max(0.0);
            if shape_w < 0.02 { shape_w = 0.0; }
        }

        if it % eval_every == 0 || it == 1 || it == iters {
            let n_eval = (n_val * 2).min(4096) as i32;
            let n_val_i = n_val as i32;
            let seed = 42u64;
            let p_cut = 0.05f32;

            // Eval 1-ply
            let te1 = Instant::now();
            cu.upload(d_stats, &zero_st)?;
            let mode1 = 1i32;
            let mut pe1 = args!(d_w, d_val_pool, n_val_i, d_tl, d_tr, n_eval, seed, mode1, p_cut, d_stats);
            cu.launch(k_eval, (n_eval as u32 + 127) / 128, 128, 0, &mut pe1)?;
            cu.sync()?;
            let mut s1 = [0i32; 2];
            cu.download(d_stats, &mut s1)?;
            let dt1 = te1.elapsed().as_secs_f64();

            // Eval 2-ply
            let te2 = Instant::now();
            cu.upload(d_stats, &zero_st)?;
            let mode2 = 2i32;
            let mut pe2 = args!(d_w, d_val_pool, n_val_i, d_tl, d_tr, n_eval, seed, mode2, p_cut, d_stats);
            cu.launch(k_eval, (n_eval as u32 + 127) / 128, 128, 0, &mut pe2)?;
            cu.sync()?;
            let mut s2 = [0i32; 2];
            cu.download(d_stats, &mut s2)?;
            let dt2 = te2.elapsed().as_secs_f64();

            println!(
                "iter {it:4}/{iters} ({:5.1}s, {:6.1}k ep, {:5.1}M mv, avmv={:5.1}, sw={:.2}) | train:{:5.2}% | VAL 1-ply: {:5.2}% ({:6.0} g/s) | VAL 2-ply: {:5.2}% ({:5.1} g/s)",
                t0.elapsed().as_secs_f64(),
                total_ep as f64 / 1e3,
                total_mv as f64 / 1e6,
                st[1] as f64 / n_envs as f64,
                shape_w,
                100.0 * st[0] as f64 / n_envs as f64,
                100.0 * s1[0] as f64 / n_eval as f64,
                n_eval as f64 / dt1,
                100.0 * s2[0] as f64 / n_eval as f64,
                n_eval as f64 / dt2
            );
        }
    }

    // Final 3-ply adaptive eval on validation set!
    let n_eval = (n_val * 2).min(2048) as i32;
    let n_val_i = n_val as i32;
    let seed = 42u64;
    let mode3 = 3i32;
    let p_cut = 0.05f32;
    let te3 = Instant::now();
    cu.upload(d_stats, &zero_st)?;
    let mut pe3 = args!(d_w, d_val_pool, n_val_i, d_tl, d_tr, n_eval, seed, mode3, p_cut, d_stats);
    cu.launch(k_eval, (n_eval as u32 + 127) / 128, 128, 0, &mut pe3)?;
    cu.sync()?;
    let mut s3 = [0i32; 2];
    cu.download(d_stats, &mut s3)?;
    let dt3 = te3.elapsed().as_secs_f64();
    println!(
        "FINAL VAL adaptive 2/3-ply ({n_eval} games in {:.2}s): {:5.2}% ({:.1} g/s)",
        dt3,
        100.0 * s3[0] as f64 / n_eval as f64,
        n_eval as f64 / dt3
    );

    // Save FP16 weights!
    let mut wf = vec![0.0f32; n_weights];
    cu.download(d_w, &mut wf)?;
    let mut w16: Vec<u16> = Vec::with_capacity(n_weights);
    for &x in &wf {
        w16.push(f32_to_f16_bits(x));
    }
    let mut fh = std::io::BufWriter::new(std::fs::File::create(out_path)?);
    let bytes = unsafe { std::slice::from_raw_parts(w16.as_ptr() as *const u8, w16.len() * 2) };
    fh.write_all(bytes)?;
    fh.flush()?;
    println!("Saved FP16 weights to {out_path} ({:.2} MB)", bytes.len() as f64 / 1e6);
    Ok(())
}
