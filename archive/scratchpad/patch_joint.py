import os, sys
def patch(path, reps):
    s = open(path).read()
    for old, new, cnt in reps:
        assert s.count(old) == cnt, (path, old[:70], s.count(old))
        s = s.replace(old, new)
    open(path + '.new', 'w').write(s); os.replace(path + '.new', path)

# ---------------- kernel
k = 'kernels/td.cu'
reps = []
# 1. the late-only offset in the two update functions
reps.append(("    WT *W = W0 + (size_t)st * NP * T6;\n", "    WT *W = W0 + (size_t)(st - LATEOFF) * NP * T6;\n", 2))
reps.append(("""#ifndef A2MASK
#define A2MASK (1 << (STAGES - 1))
#endif
""", """#ifndef A2MASK
#define A2MASK (1 << (STAGES - 1))
#endif
// LATEONLY: the weight buffer holds the late tables only (table 1 first). gpu_eval uses it, and train_gpu with
// G2048_LATEONLY, where every game starts from a pooled late board and no board of the first table is ever played.
#ifdef LATEONLY
#define LATEOFF 1
#else
#define LATEOFF 0
#endif
""", 1))
# 2. ENDWIN: the game ends when its afterstate holds a 32768, after the bootstrap update
reps.append(("""#ifdef ENDLATE
        // Training of the earlier stages against a frozen last stage""", """#ifdef ENDWIN
        // Training of the tables that are played before the 32768 (G2048_ENDWIN): the game ends when its afterstate holds
        // a 32768. The update above used the target reward + V(afterstate), so the boards before it lose nothing, and
        // no move is spent after the win. The boards with a 32768 are then never updated: their table must be frozen.
        if (ba & (ba >> 1) & (ba >> 2) & (ba >> 3) & 0x1111111111111111ULL) {
            if (g.flags & 1) { atomicAdd(&stats[19], 1ULL); atomicAdd(&stats[20], 1ULL); if (!(g.flags & 4)) atomicAdd(&stats[21], 1ULL); }
            else { atomicAdd(&stats[0], 1ULL); atomicAdd(&stats[1], (unsigned long long)(g.score + br)); atomicAdd(&stats[2 + 15], 1ULL); }
            moves++;
#ifdef LAMBDA
            for (int k = 0; k < TRACE; k++) hh[k] = 0;
#endif
            g.prev = 0; g.score = 0; g.flags = 0;
            unsigned int pn = pool_size > 0 ? *(volatile unsigned int *)pool_n : 0;
            u64 r = rng_next(g.rng);
            if (pn > 0 && (float)(r >> 40) * (1.0f / 16777216.0f) < restart_p) {
                g.b = pool[(u32)(r & 0xFFFFFFFF) % min(pn, (unsigned int)pool_size)]; g.flags = 3;
            } else {
                g.b = spawn_tile(spawn_tile(0, g.rng), g.rng);
            }
            continue;
        }
#endif
#ifdef ENDLATE
        // Training of the earlier stages against a frozen last stage""", 1))
# 3. POOLCROSS: the pool takes the boards on which a game crosses a SUMSPLIT sum
reps.append(("""        if (pool_size > 0 && !(g.flags & 2)) {
            u32 mx = 0;""", """#ifdef POOLCROSS
        // G2048_POOLCROSS: the pool also takes the board on which the tile sum of a game crosses one of the SUMSPLIT sums
        // (largest tile 2^STAGE_EXP), restarted games included, so the restarts spread over the entries of all the
        // bands. A game crosses each sum once. These boards rotate through the slots from POOLBASE on; the slots below
        // POOLBASE keep the boards of the pool file (G2048_POOLFILE), and pool_n starts at POOLBASE.
        if (pool_size > POOLBASE) {
            u32 mxc = 0, s1 = 0;
            for (int i = 0; i < 16; i++) { u32 e = (u32)((g.b >> (4 * i)) & 0xF); mxc = max(mxc, e); s1 += e ? (1u << e) : 0u; }
            if ((int)mxc == STAGE_EXP) {
                u32 s0 = 0;
                for (int i = 0; i < 16; i++) { u32 e = (u32)((ba >> (4 * i)) & 0xF); s0 += e ? (1u << e) : 0u; }
                const u32 cr[] = {SUMSPLIT}; int hit = 0;
                for (int i = 0; i < (int)(sizeof(cr) / sizeof(u32)); i++) hit |= (s0 < cr[i] && s1 >= cr[i]);
                if (hit) { unsigned int k = atomicAdd(pool_n, 1u); pool[POOLBASE + (k - POOLBASE) % (unsigned int)(pool_size - POOLBASE)] = g.b; }
            }
        }
#endif
        if (pool_size > 0 && !(g.flags & 2)) {
            u32 mx = 0;""", 1))
patch(k, reps)

# ---------------- host
h = 'src/bin/train_gpu.rs'
reps = []
reps.append(("""    // G2048_ENDLATE: a game ends when its afterstate enters the last stage (training of the earlier stages against a
""", """    // G2048_ENDWIN: a game ends when its afterstate holds a 32768, after the update that bootstraps from it (kernels/td.cu `ENDWIN`)
    if std::env::var("G2048_ENDWIN").is_ok() { assert!(!dbl && wk.is_none()); opts.push("-DENDWIN"); }
    // G2048_POOLFILE=FILE (u64 boards): the restart pool starts with these boards and keeps them, and every game slot
    // starts from one of them. G2048_POOLCROSS: the rest of the pool takes the boards on which a game crosses a
    // G2048_SUMSPLIT sum (kernels/td.cu `POOLCROSS`).
    let pool_file: Vec<u64> = std::env::var("G2048_POOLFILE").ok().map(|p| std::fs::read(&p).expect("pool file").chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect()).unwrap_or_default();
    assert!(pool_file.len() < 65536, "the pool file must leave room in the 65536 slots");
    let pbdef = format!("-DPOOLBASE={}", pool_file.len());
    if std::env::var("G2048_POOLCROSS").is_ok() { assert!(sumsplit.is_some() && !pool_file.is_empty() && poolsum.is_none()); opts.push("-DPOOLCROSS"); opts.push(&pbdef); }
    // G2048_LATEONLY: the GPU holds the late tables only (512 MiB less). The first table stays in the host's memory for
    // the saves. No game may ever play a board of the first table: every game starts from the pool file and
    // G2048_RESTART must be 1.
    let lateonly = std::env::var("G2048_LATEONLY").is_ok();
    if lateonly { assert!(stages >= 2 && !dbl && !tc && fvi.is_none() && !pool_file.is_empty(), "G2048_LATEONLY needs stages, a pool file, and no DOUBLE, TC or FVI"); opts.push("-DLATEONLY"); }
    // G2048_ENDLATE: a game ends when its afterstate enters the last stage (training of the earlier stages against a
""", 1))
reps.append(("""    let wlen = stages * np * 16usize.pow(ts as u32);
    let copies = if dbl || fvi.is_some() { 2 } else { 1 };
    let dw = cu.alloc(copies * wlen * if w64 { 8 } else { 4 })?;
    let wpath = format!("weights/{name}.bin");
    if let Ok(bytes) = std::fs::read(&wpath) {
        let mut w: Vec<f32> = bytes.chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
""", """    let wlen_file = stages * np * 16usize.pow(ts as u32);
    // with G2048_LATEONLY the device buffer starts at the second table, and `head` keeps the first one for the saves
    let tlen = np * 16usize.pow(ts as u32);
    let wlen = if lateonly { wlen_file - tlen } else { wlen_file };
    let mut head: Vec<f32> = Vec::new();
    let copies = if dbl || fvi.is_some() { 2 } else { 1 };
    let dw = cu.alloc(copies * wlen * if w64 { 8 } else { 4 })?;
    let wpath = format!("weights/{name}.bin");
    assert!(!lateonly || std::path::Path::new(&wpath).exists(), "G2048_LATEONLY resumes from a file");
    if let Ok(bytes) = std::fs::read(&wpath) {
        let mut w: Vec<f32> = bytes.chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
        if lateonly { assert_eq!(w.len(), wlen_file, "G2048_LATEONLY needs a file with all the tables"); head = w[..tlen].to_vec(); w.drain(..tlen); }
""", 1))
reps.append(("""    let games: Vec<Game> = (0..n).map(|i| Game { b: new_game(&mut rng), prev: 0, rng: i as u64 * 0x9E3779B97F4A7C15 + 99, score: 0, flags: 0 }).collect();
""", """    let games: Vec<Game> = if pool_file.is_empty() { (0..n).map(|i| Game { b: new_game(&mut rng), prev: 0, rng: i as u64 * 0x9E3779B97F4A7C15 + 99, score: 0, flags: 0 }).collect() }
        else { (0..n).map(|i| Game { b: pool_file[i % pool_file.len()], prev: 0, rng: i as u64 * 0x9E3779B97F4A7C15 + 99, score: 0, flags: 3 }).collect() };
""", 1))
reps.append(("""    let dpool = cu.alloc(65536 * 8)?; let dpn = cu.alloc(4)?; cu.zero(dpn, 4)?;
""", """    let dpool = cu.alloc(65536 * 8)?; let dpn = cu.alloc(4)?; cu.zero(dpn, 4)?;
    if !pool_file.is_empty() {
        assert!(restart_1 > 0.0, "G2048_POOLFILE needs G2048_RESTART");
        assert!(!lateonly || (restart_1 == 1.0 && restart_2 == 1.0), "G2048_LATEONLY needs G2048_RESTART=1");
        let mut pb = pool_file.clone(); pb.resize(65536, 0); cu.upload(dpool, &pb)?; cu.upload(dpn, &[pool_file.len() as u32])?;
        println!("pool file: {} boards", pool_file.len());
    }
""", 1))
reps.append(("save(&cu, dw, wlen, w64, dbl, &wpath)?; last_save = el; }", "save(&cu, dw, wlen, w64, dbl, &wpath, &head)?; last_save = el; }", 1))
reps.append(("""save(&cu, dw, wlen, w64, dbl, &format!("weights/{name}_t{t:.0}.bin"))?;""", """save(&cu, dw, wlen, w64, dbl, &format!("weights/{name}_t{t:.0}.bin"), &head)?;""", 1))
reps.append(("""    save(&cu, dw, wlen, w64, dbl, &wpath)?;
    Ok(())""", """    save(&cu, dw, wlen, w64, dbl, &wpath, &head)?;
    Ok(())""", 1))
reps.append(("fn save(cu: &Cuda, dw: u64, wlen: usize, w64: bool, dbl: bool, path: &str) -> anyhow::Result<()> {", "fn save(cu: &Cuda, dw: u64, wlen: usize, w64: bool, dbl: bool, path: &str, head: &[f32]) -> anyhow::Result<()> {", 1))
reps.append(("""    let mut f = std::io::BufWriter::with_capacity(1 << 22, std::fs::File::create(format!("{path}.tmp"))?);
    for i in 0..wlen {""", """    let mut f = std::io::BufWriter::with_capacity(1 << 22, std::fs::File::create(format!("{path}.tmp"))?);
    // G2048_LATEONLY: the first table never went to the device, it is written back as it was read
    for x in head { f.write_all(&x.to_le_bytes())?; }
    for i in 0..wlen {""", 1))
patch(h, reps)
print("patched")
