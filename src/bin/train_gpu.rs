//! TD(0) n-tuple training on the GPU. Usage: train_gpu NAME SECONDS [games] [alpha] [atomic 0/1] [steps/launch]
//! Writes runs/NAME.csv (one row per ~5 s window) and weights/NAME.bin.
use g2048::{args, board::*, cuda::Cuda, gdr1::{Gdr1RankerFlat, Gdr1Table}};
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
    let src = include_str!("../../kernels/td.cu")
        .replace("#include \"board.cuh\"", include_str!("../../kernels/board.cuh"))
        .replace("#include \"gdr1_device.cuh\"", include_str!("../../kernels/gdr1_device.cuh"));
    let reward: u32 = a.get(7).map(|s| s.parse().unwrap()).unwrap_or(0);
    let rdef = format!("-DREWARD={reward}");
    let mut opts: Vec<&str> = if atomic { vec!["-DATOMIC"] } else { vec![] };
    opts.push(&rdef);
    // network: G2048_NET=4x6 (default) or 8x6 (TDL2048 patterns, hex cell labels row-major)
    let net = std::env::var("G2048_NET").unwrap_or("4x6".into());
    let has_rel8 = net == "16x6+4x8r";
    let pats: &[&str] = if net == "8x6" { &["012456", "456789", "012345", "234569", "01259a", "345678", "134567", "01489a"] }
                        else if net == "16x6" || net == "16x6+4x8r" {
                            &[
                                "012456", "456789", "012345", "234569", "01259a", "345678", "134567", "01489a",
                                "012347", "012356", "012458", "45679a", "012569", "012489", "01569a", "12569a",
                            ]
                        }
                        else if net == "8x5" { &["01234", "01245", "12456", "45678", "01256", "01458", "12569", "569ae"] }
                        else if net == "4x7" { &["0123456", "456789a", "0124568", "45689ad"] }
                        else { &["012345", "456789", "012456", "45689a"] };
    let ts = pats[0].len();
    let tsdef = format!("-DTS={ts}");
    opts.push(&tsdef);
    let np6 = pats.len();
    let np = if has_rel8 { np6 + 4 } else { np6 };
    // G2048_LOWDIGIT=aaaaaaaa[:bbbbbbbb]: device layout of the tables (src/net.rs `digit_orders`). The kernel gets the
    // cells of each pattern in the device order, the tables are reordered at the load and back at every write.
    let orders: Option<Vec<Vec<usize>>> = std::env::var("G2048_LOWDIGIT").ok().map(|sp| g2048::net::digit_orders(&sp, pats.len(), ts));
    let cells: Vec<String> = pats.iter().enumerate().flat_map(|(p, pt)| { let c: Vec<u32> = pt.chars().map(|c| c.to_digit(16).unwrap()).collect();
        (0..ts).map(|k| c[orders.as_ref().map_or(k, |o| o[p][k])].to_string()).collect::<Vec<_>>() }).collect();
    let pdef = format!("-DPATS={{{}}}", cells.join(","));
    let npdef = format!("-DNP={np}");
    let np6def = format!("-DNP6={np6}");
    opts.push(&pdef); opts.push(&npdef); opts.push(&np6def);
    let r8_mult: f32 = std::env::var("G2048_R8_MULT").ok().map(|s| s.parse().unwrap()).unwrap_or(1.0);
    let r8def = format!("-DR8_MULT={r8_mult:.6}f");
    if has_rel8 { assert!(orders.is_none(), "16x6+4x8r does not support G2048_LOWDIGIT"); opts.push("-DHAS_REL8"); opts.push(&r8def); }
    let maxr = std::env::var("G2048_MAXREG").ok().map(|r| format!("-maxrregcount={r}"));
    if let Some(m) = &maxr { opts.push(m); }
    // G2048_CDEF=-DA=1,-DB: extra compiler options for diagnostics (runs/gpusweep.sh)
    let cdef: Vec<String> = std::env::var("G2048_CDEF").ok().map(|s| s.split(',').map(|x| x.to_string()).collect()).unwrap_or_default();
    for c in &cdef { opts.push(c); }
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
    // G2048_SROUND: stochastic rounding of the float32 updates (kernels/td.cu `sround`), for low rates without W64
    if std::env::var("G2048_SROUND").is_ok() { assert!(!w64, "G2048_SROUND is for float32 weights"); opts.push("-DSROUND"); }
    // G2048_WDAMP=RATE,RAD: exact zero-bias deadzone nullspace damping (kills collinear +/-160k drift!)
    let wdamp_defs: Option<(String, String)> = std::env::var("G2048_WDAMP").ok().map(|s| {
        let p: Vec<f32> = s.split(',').map(|x| x.parse().expect("G2048_WDAMP=rate,radius")).collect();
        assert_eq!(p.len(), 2, "G2048_WDAMP expects rate,radius");
        (format!("-DWDAMP={:?}f", p[0]), format!("-DWDRAD={:?}f", p[1]))
    });
    if let Some((a, b)) = &wdamp_defs { opts.push(a); opts.push(b); }
    if tc { opts.push("-DTC"); }
    let tc_all = std::env::var("G2048_TC_ALL").is_ok();
    if tc_all { assert!(tc, "G2048_TC_ALL needs G2048_TC"); opts.push("-DTC_ALL"); }
    let post32k_stage = std::env::var("G2048_POST32K_STAGE").is_ok();
    if post32k_stage { opts.push("-DPOST32K_STAGE"); }
    // G2048_DOUBLE: double learning with two copies of the weights (MATH.md Lemma 12); saves their average
    let dbl = std::env::var("G2048_DOUBLE").is_ok();
    assert!(!(dbl && tc), "G2048_DOUBLE does not support TC");
    // G2048_HASHBITS=H: compress each 16^TS tuple table into 2^H entries via SplitMix multiplicative hash (L2-resident!)
    let hashbits: Option<u32> = std::env::var("G2048_HASHBITS").ok().map(|s| s.parse().unwrap());
    let hbdef = hashbits.map(|h| format!("-DHASHBITS={h}"));
    if let Some(d) = &hbdef { opts.push(d); }
    let lateonly = std::env::var("G2048_LATEONLY").is_ok();
    let t6_entries: usize = match hashbits { Some(h) => 1usize << h, None => 16usize.pow(ts as u32) };
    let wlen0 = stages * np * t6_entries;
    let wlen_dev = if lateonly { (stages - 1) * np * t6_entries } else { wlen0 };
    let wdef = format!("-DWLEN={wlen_dev}ULL");
    if dbl { opts.push("-DDOUBLE"); opts.push(&wdef); }
    // G2048_SIB = m: one afterstate the player did not take gets a one-step update at m times the rate (kernels/td.cu)
    let sib: Option<f32> = std::env::var("G2048_SIB").ok().map(|s| s.parse().unwrap());
    let sibdef = format!("-DSIBMULT={:?}f", sib.unwrap_or(1.0));
    if sib.is_some() { assert!(!dbl, "G2048_SIB does not support G2048_DOUBLE"); opts.push("-DSIB"); opts.push(&sibdef); }
    // G2048_SIBCLAMP=1: the sibling target is capped by the value of the best move of the same board
    if std::env::var("G2048_SIBCLAMP").is_ok() { assert!(sib.is_some()); opts.push("-DSIBCLAMP"); }
    // G2048_EXPL = eps: in stages >= G2048_EXPL_STAGE (default last stage) or sum >= G2048_EXPL_MINSUM play second best move with probability eps
    let expl: Option<f32> = std::env::var("G2048_EXPL").ok().map(|s| s.parse().unwrap());
    let expldef = format!("-DEXPL_EPS={:?}f", expl.unwrap_or(0.0));
    let expl_st_def = std::env::var("G2048_EXPL_STAGE").ok().map(|s| format!("-DEXPL_STAGE={}", s.parse::<u32>().unwrap()));
    let expl_ms_def = std::env::var("G2048_EXPL_MINSUM").ok().map(|s| format!("-DEXPL_MINSUM={}u", s.parse::<u32>().unwrap()));
    if expl.is_some() {
        assert!(!dbl, "G2048_EXPL does not support G2048_DOUBLE");
        opts.push("-DEXPL");
        opts.push(&expldef);
        if let Some(d) = &expl_st_def { opts.push(d); }
        if let Some(d) = &expl_ms_def { opts.push(d); }
    }
    // G2048_PLY3=1: the learner plays the last stage by a 3-ply search (kernels/td.cu). G2048_PLY3=sv: and the TD
    // target is the search value instead of the value of the afterstate taken.
    let ply3 = std::env::var("G2048_PLY3").ok();
    if let Some(p) = &ply3 { assert!(!dbl && (reward == 0 || reward == 4)); opts.push("-DPLY3"); if p == "sv" { opts.push("-DPLY3SV"); } }
    // G2048_PLY3C = m: where the 1-ply move differs from the search move and the search values it below V, pull V of
    // that rejected afterstate down toward its search value, at m times the rate
    let ply3c_def = std::env::var("G2048_PLY3C").ok().map(|x| { let m: f32 = x.parse().unwrap(); format!("-DPLY3C={m:?}f") });
    if let Some(d) = &ply3c_def { assert!(ply3.is_some()); opts.push(d); }
    // G2048_WINK=K: win objective, a game ends when it makes a 32768 and that afterstate is worth K (journal 2026-11-10)
    let wk = std::env::var("G2048_WINK").ok().map(|x| format!("-DWINK=({:?}f)", x.parse::<f32>().unwrap()));
    if let Some(d) = &wk { assert!(!dbl && (reward == 0 || reward == 4)); opts.push(d); }
    // G2048_VHT2=PATH / G2048_GDR1=PATH: optional exact Dirichlet boundary on GPU (uses exact P * WINK!)
    let vht2_path = std::env::var("G2048_VHT2").ok();
    let gdr1_path = std::env::var("G2048_GDR1").ok();
    let has_boundary = vht2_path.is_some() || gdr1_path.is_some();
    let vht2_minsum_def = std::env::var("G2048_VHT2_MINSUM").ok().map(|x| format!("-DVHT2_MINSUM={}u", x.parse::<u32>().unwrap()));
    if has_boundary { assert!(wk.is_some() && !dbl && std::env::var("G2048_LAMBDA").is_err()); opts.push("-DVHT2_BOUNDARY"); }
    if let Some(d) = &vht2_minsum_def { opts.push(d); }
    // G2048_FULLW=1: full-width target (kernels/td.cu `FULLW`): the afterstate on the path learns the exact expectation
    // over all spawns of the best reward + value, about three times the reads per position
    if std::env::var("G2048_FULLW").is_ok() { assert!(ply3.is_none() && std::env::var("G2048_FVI").is_err(), "G2048_FULLW goes with plain TD"); opts.push("-DFULLW"); }
    // G2048_DEATHV=X: a dead board inside the search of PLY3 is worth X instead of 0
    let dvd = std::env::var("G2048_DEATHV").ok().map(|x| format!("-DDEATHV=({:?}f)", x.parse::<f32>().unwrap()));
    if let Some(d) = &dvd { opts.push(d); }
    // G2048_FVI=TEACHER_FILE: fitted value iteration with a frozen teacher (kernels/td.cu `FVI`). The student is
    // weights/NAME.bin, the teacher is uploaded behind it and never written. G2048_FVIPLAY=teacher: the games follow
    // the teacher's 2-ply move instead of the student's 1-ply move.
    let fvi = std::env::var("G2048_FVI").ok();
    let fviplay = std::env::var("G2048_FVIPLAY").map(|x| x == "teacher").unwrap_or(false);
    // G2048_FVITOP=K: only the K best moves of the student get the update (1 = the move it takes, 2 = and the runner-up)
    let fvitop = format!("-DFVITOP={}", std::env::var("G2048_FVITOP").ok().map(|x| x.parse::<u32>().unwrap()).unwrap_or(4));
    // G2048_FVICLIP=C: the error of every student update is clipped to +-C
    let fviclip = std::env::var("G2048_FVICLIP").ok().map(|x| format!("-DFVICLIP={:?}f", x.parse::<f32>().unwrap()));
    if fvi.is_some() { assert!(!dbl && !tc && ply3.is_none() && sib.is_none() && expl.is_none() && (reward == 0 || reward == 4)); opts.push("-DFVI"); opts.push(&wdef); opts.push(&fvitop); if let Some(c) = &fviclip { opts.push(c); }
        // G2048_FVITD=1: no regression. The student gets the plain TD update on the path of the game (with G2048_FVIPLAY=teacher: the evaluation of the teacher's 2-ply player).
        if std::env::var("G2048_FVITD").is_ok() { opts.push("-DFVITD"); } }
    // G2048_LAMBDA=l: TD(lambda) with a trace of G2048_TRACE afterstates behind the previous one (default 3), see
    // kernels/td.cu `LAMBDA`
    // G2048_POOLSTAGE: the restart pool takes the boards that first hold a 16384 and an 8192 (entry of the third stage)
    if std::env::var("G2048_POOLSTAGE").is_ok() { opts.push("-DPOOLSTAGE"); }
    // G2048_TIGHT=K (with 3 stages): the third table takes the boards with a 16384 and at most K empty cells (kernels/td.cu `TIGHT`)
    let tight = std::env::var("G2048_TIGHT").ok().map(|k| format!("-DTIGHT={}", k.parse::<u32>().unwrap()));
    if let Some(t) = &tight { opts.push(t); }
    // G2048_SUMSPLIT=S: with 3 stages the third table takes the boards with a 16384, no 32768 and a tile sum of S or more.
    // G2048_POOLSUM=S: the restart pool takes a board when its tile sum first reaches S (largest tile 16384).
    let sumsplit = std::env::var("G2048_SUMSPLIT").ok().map(|k| format!("-DSUMSPLIT={}", k.split(',').map(|x| x.parse::<u32>().unwrap().to_string()).collect::<Vec<_>>().join(",")));
    if let Some(t) = &sumsplit { opts.push(t); }
    let poolsum = std::env::var("G2048_POOLSUM").ok().map(|k| format!("-DPOOLSUM={}", k.parse::<u32>().unwrap()));
    if let Some(t) = &poolsum { opts.push(t); }
    // The file must hold 2 tables, one per tile sum of G2048_SUMSPLIT (a rising list is allowed) and one for G2048_TIGHT.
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
        let p32_extra = if post32k_stage { 2 } else { 0 };
        assert_eq!(stages, 2 + n + tight.is_some() as usize + p32_extra, "G2048_STAGES does not match G2048_SUMSPLIT and G2048_TIGHT");
    }
    // G2048_A2MASK=m: the tables whose bit is set in m learn at the rate G2048_ALPHA2 (default: the last table only)
    let a2mask = std::env::var("G2048_A2MASK").ok().map(|k| format!("-DA2MASK={}", k.parse::<u32>().unwrap()));
    if let Some(t) = &a2mask { opts.push(t); }
    // G2048_ENDWIN: a game ends when its afterstate holds a 32768, after the update that bootstraps from it (kernels/td.cu `ENDWIN`)
    if std::env::var("G2048_ENDWIN").is_ok() { assert!(!dbl && wk.is_none()); opts.push("-DENDWIN"); }
    // G2048_POOLFILE=FILE (u64 boards): the restart pool starts with these boards and keeps them, and every game slot
    // starts from one of them. G2048_POOLCROSS: the rest of the pool takes the boards on which a game crosses a
    // G2048_SUMSPLIT sum (kernels/td.cu `POOLCROSS`).
    let pool_file: Vec<u64> = std::env::var("G2048_POOLFILE").ok().map(|p| std::fs::read(&p).expect("pool file").chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect()).unwrap_or_default();
    assert!(pool_file.len() < 65536, "the pool file must leave room in the 65536 slots");
    let pbdef = format!("-DPOOLBASE={}", pool_file.len());
    if std::env::var("G2048_POOLCROSS").is_ok() { assert!(sumsplit.is_some() && !pool_file.is_empty() && poolsum.is_none()); opts.push("-DPOOLCROSS"); opts.push(&pbdef); }
    // G2048_POOLAFTER=lo,hi: the slots lo..hi-1 of the pool file hold afterstates (kernels/td.cu `POOLAFTER`)
    let padef = std::env::var("G2048_POOLAFTER").ok().map(|v| { let p: Vec<usize> = v.split(',').map(|x| x.parse().unwrap()).collect(); assert!(p.len() == 2 && p[0] < p[1] && p[1] <= pool_file.len()); format!("-DPOOLAFTER={},{}", p[0], p[1]) });
    if let Some(d) = &padef { opts.push(d); }
    // G2048_POOLPUSH=n: with POOLAFTER, a move pushes an afterstate the player did not take into the pool with probability 1/n
    let ppdef = std::env::var("G2048_POOLPUSH").ok().map(|v| { let n: u32 = v.parse().unwrap(); assert!(n.is_power_of_two() && padef.is_some()); format!("-DPOOLPUSH={n}") });
    if let Some(d) = &ppdef { opts.push(d); }
    // G2048_POOLPUSHJ=m: with POOLPUSH, the probability is 1/m on an overdue board (kernels/td.cu `overdue`)
    let pjdef = std::env::var("G2048_POOLPUSHJ").ok().map(|v| { let n: u32 = v.parse().unwrap(); assert!(n.is_power_of_two() && ppdef.is_some()); format!("-DPOOLPUSHJ={n}") });
    if let Some(d) = &pjdef { opts.push(d); }
    // G2048_FORM=block[:LO:HI] (networks agent 2026-11-20): on a board with a tile sum in [LO, HI) (default 24576 to 32768)
    // the game plays its best move among those whose afterstate keeps the 2x2 corner block (kernels/td.cu `block4d`), if any.
    let fmdef = std::env::var("G2048_FORM").ok().map(|v| { let p: Vec<&str> = v.split(':').collect(); assert!(p[0] == "block", "G2048_FORM: only block");
        let (lo, hi): (u64, u64) = if p.len() >= 3 { (p[1].parse().unwrap(), p[2].parse().unwrap()) } else { (24576, 32768) };
        println!("form: block from a tile sum of {lo} to {hi}"); format!("-DFORM -DFORMLO={lo}ull -DFORMHI={hi}ull") });
    let fmparts: Vec<String> = fmdef.map(|d| d.split(' ').map(|s| s.to_string()).collect()).unwrap_or_default();
    for d in &fmparts { opts.push(d); }
    // G2048_LATEONLY: the GPU holds the late tables only (512 MiB less). The first table stays in the host's memory for
    // the saves. No game may ever play a board of the first table: every game starts from the pool file and
    // G2048_RESTART must be 1.
    if lateonly { assert!(stages >= 2 && !dbl && !tc && !pool_file.is_empty(), "G2048_LATEONLY needs stages, a pool file, and no DOUBLE or TC"); opts.push("-DLATEONLY"); }
    // G2048_ENDLATE: a game ends when its afterstate enters the last stage (training of the earlier stages against a
    // frozen last stage, see kernels/td.cu `ENDLATE`)
    if std::env::var("G2048_ENDLATE").is_ok() { assert!(stages >= 2 && !dbl); opts.push("-DENDLATE"); }
    let lam: Option<f32> = std::env::var("G2048_LAMBDA").ok().map(|s| s.parse().unwrap());
    let trace: usize = std::env::var("G2048_TRACE").ok().map(|s| s.parse().unwrap()).unwrap_or(3);
    let lamdef = format!("-DLAMBDA={:?}f", lam.unwrap_or(0.0)); let trdef = format!("-DTRACE={trace}");
    if lam.is_some() { assert!(!dbl && ply3.is_none() && sib.is_none() && expl.is_none() && wk.is_none() && fvi.is_none() && trace >= 1); opts.push(&lamdef); opts.push(&trdef); }
    // G2048_RANK=UP,DOWN,T[,CAP[,ACT[,MODE]]] (MODE 1 = on-policy target at a jump, 2 = no update across a jump, 3 = the 2-ply score of the move taken as the target at a jump) (ACT = probability that the game takes the 2-ply move where adv > T; ONP = 1: the previous afterstate then learns the score of the move taken): the 1-ply learner imitates its own 2-ply search by a rank update (kernels/td.cu `RANK`).
    // G2048_RANKONLY: no TD update in that run.
    let rank: Option<Vec<f32>> = std::env::var("G2048_RANK").ok().map(|s| s.split(',').map(|x| x.parse().unwrap()).collect());
    let rankonly = std::env::var("G2048_RANKONLY").is_ok();
    let rankdefs: Vec<String> = rank.as_ref().map(|r| vec![format!("-DRANK_UP={:?}f", r[0]), format!("-DRANK_DOWN={:?}f", r[1]), format!("-DRANK_T={:?}f", r[2]), format!("-DRANK_CAP={:?}f", r.get(3).copied().unwrap_or(1e30))].into_iter().chain(r.get(4).map(|x| format!("-DRANK_ACT={:?}f", x))).chain(r.get(5).filter(|x| **x > 0.0).map(|x| if *x >= 3.0 { "-DRANK_SV".to_string() } else if *x >= 2.0 { "-DRANK_CUT".to_string() } else { "-DRANK_ONP".to_string() })).collect()).unwrap_or_default();
    if rank.is_some() {
        assert!(!dbl && !tc && ply3.is_none() && sib.is_none() && expl.is_none() && wk.is_none() && fvi.is_none() && lam.is_none() && reward == 0);
        opts.push("-DRANK"); for d in &rankdefs { opts.push(d); }
    }
    let ks = cu.compile(&src, &["td_run", "fill"], &opts)?;
    let k = &ks[0];
    println!("net {net} oi {oi} regs/spill {:?}  games {n} alpha {alpha} atomic {atomic}", cu.regs(k));
    let t = Tables::new();
    let tl: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_left[r as usize]).collect();
    let tr: Vec<u16> = (0..65536u32).map(|r| r as u16 ^ t.row_right[r as usize]).collect();
    let (dtl, dtr, dsl, dsr) = (cu.alloc(131072)?, cu.alloc(131072)?, cu.alloc(262144)?, cu.alloc(262144)?);
    cu.upload(dtl, &tl)?; cu.upload(dtr, &tr)?; cu.upload(dsl, &t.score_left)?; cu.upload(dsr, &t.score_right)?;
    let wlen_file = stages * np * t6_entries;
    // with G2048_LATEONLY the device buffer starts at the second table, and `head` keeps the first one for the saves
    let tlen = np * t6_entries;
    let wlen = if lateonly { wlen_file - tlen } else { wlen_file };
    let mut head: Vec<f32> = Vec::new();
    let copies = if dbl || fvi.is_some() { 2 } else { 1 };
    let dw = cu.alloc(copies * wlen * if w64 { 8 } else { 4 })?;
    let wpath = format!("weights/{name}.bin");
    assert!(!lateonly || std::path::Path::new(&wpath).exists(), "G2048_LATEONLY resumes from a file");
    if let Ok(mut fh) = std::fs::File::open(&wpath) {
        // One buffer, filled in place. The first version read the bytes and then built a second vector from them:
        // 11.8 GB at its peak for the 11-table file, and the planner's 9 GB cap killed the job (2026-11-11).
        let flen = fh.metadata()?.len() as usize / 4;
        let mut w: Vec<f32> = vec![0f32; flen];
        { use std::io::Read as _; fh.read_exact(unsafe { std::slice::from_raw_parts_mut(w.as_mut_ptr() as *mut u8, flen * 4) })?; }
        drop(fh);
        if lateonly { assert_eq!(w.len(), wlen_file, "G2048_LATEONLY needs a file with all the tables"); head = w[..tlen].to_vec(); w.drain(..tlen); }
        // a single-stage file starts every stage from the same weights
        while w.len() < wlen { let c = w[..tlen].to_vec(); w.extend_from_slice(&c); }
        w.truncate(wlen); if dbl { let c = w.clone(); w.extend_from_slice(&c); }
        if let Some(tp) = &fvi {
            let mut tfh = std::fs::File::open(tp)?;
            let tflen = tfh.metadata()?.len() as usize / 4;
            let expected_t = if lateonly { wlen_file } else { wlen };
            assert_eq!(tflen, expected_t, "the teacher file must hold the same network as the student");
            if lateonly {
                use std::io::{Seek as _, SeekFrom};
                tfh.seek(SeekFrom::Start((tlen * 4) as u64))?;
            }
            let base = w.len();
            w.resize(base + wlen, 0f32);
            { use std::io::Read as _; tfh.read_exact(unsafe { std::slice::from_raw_parts_mut(w[base..].as_mut_ptr() as *mut u8, wlen * 4) })?; }
            println!("teacher {tp}");
        }
        if let Some(o) = &orders { assert!(!w64 && !dbl && fvi.is_none() && !tc, "G2048_LOWDIGIT needs plain float32 training"); g2048::net::permute_tables(&mut w, np, ts, o, true); }
        if w64 { let w8: Vec<f64> = w.iter().map(|&x| x as f64).collect(); cu.upload(dw, &w8)?; } else { cu.upload(dw, &w)?; }
        println!("resumed {wpath} ({} stage(s), alpha2 x{alpha2_mult})", stages);
    } else {
        let v = oi / (8 * np) as f32; let nn = (copies * wlen) as u64; let v8 = v as f64;
        if w64 { cu.launch(&ks[1], ((copies * wlen + 255) / 256) as u32, 256, 0, &mut args!(dw, v8, nn))?; }
        else { cu.launch(&ks[1], ((copies * wlen + 255) / 256) as u32, 256, 0, &mut args!(dw, v, nn))?; }
        cu.sync()?;
    }
    // G2048_EMA=FILE: the trainer keeps a moving average of the weights in host memory and writes it to FILE (the whole
    // network, same layout as the weight file). Every G2048_EMA_EVERY seconds (default 120) the tables from
    // G2048_EMA_FIRST on (default 1) are folded in, one table after each launch:
    // average += (weights - average) / min(folds, G2048_EMA_WINDOW) (default 40 folds). The lower tables are written as
    // they are. FILE is written every G2048_EMA_SAVE seconds (default 1800) and at the end, with the number of folds
    // in FILE.n, and a later run goes on from both. Before 2026-11-11 a script folded the 600 s saves into a file on
    // the disk: 11.8 GB written per 10 minutes for the 11-table network.
    let lateoff = if lateonly { 1 } else { 0 };
    let lay: Lay = orders.clone().map(|o| (o, np, ts));
    let envf = |k: &str, d: f64| std::env::var(k).ok().map(|s| s.parse::<f64>().unwrap()).unwrap_or(d);
    let mut ema: Option<Ema> = None;
    if let Ok(ep) = std::env::var("G2048_EMA") {
        assert!(!w64 && !dbl, "G2048_EMA needs float32 weights and no DOUBLE");
        let first = envf("G2048_EMA_FIRST", 1.0) as usize;
        assert!(first >= lateoff && first < stages);
        let np_ = format!("{ep}.n");
        let (image, n0) = if std::path::Path::new(&ep).exists() && std::path::Path::new(&np_).exists() {
            let mut fh = std::fs::File::open(&ep)?;
            assert_eq!(fh.metadata()?.len() as usize, wlen_file * 4, "the average file does not hold this network");
            let mut im = vec![0f32; wlen_file];
            { use std::io::Read as _; fh.read_exact(unsafe { std::slice::from_raw_parts_mut(im.as_mut_ptr() as *mut u8, wlen_file * 4) })?; }
            if let Some((o, np, ts)) = &lay { g2048::net::permute_tables(&mut im[lateoff * tlen..], *np, *ts, o, true); }
            (im, std::fs::read_to_string(&np_)?.trim().parse::<u64>()?)
        } else {
            // a new average starts as the network on the device
            let mut im = vec![0f32; wlen_file];
            if lateonly { im[..tlen].copy_from_slice(&head); }
            cu.download(dw, &mut im[lateoff * tlen..])?;
            (im, 0)
        };
        println!("moving average {ep}: {n0} folds so far, tables {first}.. every {} s, window {} folds, written every {} s",
                 envf("G2048_EMA_EVERY", 120.0), envf("G2048_EMA_WINDOW", 40.0), envf("G2048_EMA_SAVE", 1800.0));
        let (tx, rx) = std::sync::mpsc::sync_channel::<EmaMsg>(2);
        let (btx, brx) = std::sync::mpsc::channel::<Vec<f32>>();
        let lay2 = lay.clone();
        let h = std::thread::spawn(move || ema_worker(image, tlen, lateoff, lay2, ep, rx, btx));
        ema = Some(Ema { tx, back: brx, h: Some(h), first, every: envf("G2048_EMA_EVERY", 120.0), window: envf("G2048_EMA_WINDOW", 40.0) as u64,
                         save_every: envf("G2048_EMA_SAVE", 1800.0), n: n0, next: None, last_fold: 0.0, last_save: 0.0, wait: 0.0 });
    }
    let save_every = envf("G2048_SAVE_EVERY", 600.0);
    let mut rng = Rng(12345);
    let games: Vec<Game> = if pool_file.is_empty() { (0..n).map(|i| Game { b: new_game(&mut rng), prev: 0, rng: i as u64 * 0x9E3779B97F4A7C15 + 99, score: 0, flags: 0 }).collect() }
        else { (0..n).map(|i| Game { b: pool_file[i % pool_file.len()], prev: 0, rng: i as u64 * 0x9E3779B97F4A7C15 + 99, score: 0, flags: 3 }).collect() };
    let dg = cu.alloc(n * 32)?; cu.upload(dg, &games)?;
    let ds = cu.alloc(28 * 8)?; cu.zero(ds, 28 * 8)?;
    // late-game restart pool: G2048_RESTART = probability that a new game starts from a pooled board,
    // G2048_POOLEXP = tile exponent that puts a board into the pool (14 = 16384)
    let restart_1: f32 = std::env::var("G2048_RESTART").ok().map(|s| s.parse().unwrap()).unwrap_or(0.0);
    let restart_p = restart_1;
    // G2048_WARMUP = seconds of plain 1-ply play without learning at the start. It spreads the games over the whole
    // late stage before a slow learner (G2048_PLY3) takes over. G2048_RESTART2 = restart probability after the warm-up.
    // G2048_NOLEARN: never update the weights (the run then measures the player).
    let warm: f64 = std::env::var("G2048_WARMUP").ok().map(|s| s.parse().unwrap()).unwrap_or(0.0);
    let restart_2: f32 = std::env::var("G2048_RESTART2").ok().map(|s| s.parse().unwrap()).unwrap_or(restart_1);
    let nolearn = std::env::var("G2048_NOLEARN").is_ok();
    // G2048_BASELINE = seconds after the warm-up in which the learner already plays its own way (search included) but
    // does not learn yet. The live rates of that window are the baseline the learning phase is read against.
    let baseline: f64 = std::env::var("G2048_BASELINE").ok().map(|s| s.parse().unwrap()).unwrap_or(0.0);
    let pool_exp: i32 = std::env::var("G2048_POOLEXP").ok().map(|s| s.parse().unwrap()).unwrap_or(14);
    let pool_size: i32 = if restart_p > 0.0 { 65536 } else { 0 };
    // TC accumulators (error sum E, absolute error sum A), one per weight
    let ws = if w64 { 8 } else { 4 };
    // with stages, TC runs on the last stage only unless G2048_TC_ALL is set
    let elen = if tc_all { wlen } else { wlen / stages };
    let (de, da) = if tc { (cu.alloc(elen * ws)?, cu.alloc(elen * ws)?) } else { (cu.alloc(8)?, cu.alloc(8)?) };
    if tc { cu.zero(de, elen * ws)?; cu.zero(da, elen * ws)?; }
    let dpool = cu.alloc(65536 * 8)?; let dpn = cu.alloc(4)?; cu.zero(dpn, 4)?;
    if !pool_file.is_empty() {
        assert!(restart_1 > 0.0, "G2048_POOLFILE needs G2048_RESTART");
        assert!(!lateonly || (restart_1 == 1.0 && restart_2 == 1.0), "G2048_LATEONLY needs G2048_RESTART=1");
        let mut pb = pool_file.clone(); pb.resize(65536, 0); cu.upload(dpool, &pb)?; cu.upload(dpn, &[pool_file.len() as u32])?;
        println!("pool file: {} boards", pool_file.len());
    }
    let dh = cu.alloc(n * trace * 8)?; cu.zero(dh, n * trace * 8)?;
    let mut _vht_host_ptr: *mut u8 = std::ptr::null_mut();
    let (dvht, vht_mask): (u64, u64) = if let Some(ref vp) = vht2_path {
        use std::io::Read as _;
        let mut f = std::fs::File::open(vp)?;
        let flen = f.metadata()?.len();
        let mut hdr = [0u8; 32];
        f.read_exact(&mut hdr)?;
        assert!(flen >= 32 && &hdr[0..4] == b"VHT2", "invalid VHT2 file {vp}");
        let n_slots = u64::from_le_bytes(hdr[8..16].try_into().unwrap());
        let n_entries = u64::from_le_bytes(hdr[16..24].try_into().unwrap());
        let nbytes = (n_slots * 4) as usize;
        assert_eq!(flen, 32 + nbytes as u64);
        let force_host = std::env::var("G2048_VHT2_HOST").map(|v| v != "0").unwrap_or(false);
        let vram_ptr = if force_host { None } else { cu.try_alloc(nbytes).ok() };
        if let Some(dptr) = vram_ptr {
            let mut chunk = vec![0u8; 64 * 1024 * 1024];
            let mut off = 0usize;
            while off < nbytes {
                let take = (nbytes - off).min(chunk.len());
                f.read_exact(&mut chunk[..take])?;
                cu.upload(dptr + off as u64, &chunk[..take])?;
                off += take;
            }
            println!("VHT2 boundary (GPU VRAM): {vp} ({n_entries} / {n_slots} slots, {:.2} GiB)", nbytes as f64 / (1024.0 * 1024.0 * 1024.0));
            (dptr, n_slots - 1)
        } else {
            let (hp, dp) = cu.alloc_host_mapped(nbytes)?;
            _vht_host_ptr = hp;
            let dst = unsafe { std::slice::from_raw_parts_mut(hp, nbytes) };
            let mut off = 0usize;
            while off < nbytes {
                let take = (nbytes - off).min(64 * 1024 * 1024);
                f.read_exact(&mut dst[off..off + take])?;
                off += take;
            }
            println!("VHT2 boundary (zero-copy host-mapped, 0 GiB VRAM): {vp} ({n_entries} / {n_slots} slots, {:.2} GiB)", nbytes as f64 / (1024.0 * 1024.0 * 1024.0));
            (dp, n_slots - 1)
        }
    } else {
        (0u64, 0u64)
    };
    let dgdr: u64 = if let Some(ref gp) = gdr1_path {
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct Gdr1GpuMetaRaw {
            g: u32, smin: u32, smax: u32, nfams: u32, hcap: u32, hmask: u32, total_arrs: u32, all_smin: u32,
            hkeys: u64, hvals: u64, fam_cs: u64, fam_nfree: u64, fam_nl: u64, fam_nl_core: u64, fam_fm_base: u64,
            fam_loff: u64, arr_fm: u64, hs_chunk: u64, idx_chunk: u64, r_m: u64, r_w: u64, r_t_off: u64, r_pre_off: u64,
            r_t_pool: u64, r_pre_pool: u64, data: u64,
        }
        let force_gdr_host = std::env::var("G2048_GDR1_HOST").map(|v| v != "0").unwrap_or(false);
        let mut pinned_dp: Option<u64> = None;
        let mut gdr = if force_gdr_host {
            Gdr1Table::open_into_buf(gp, |sz| {
                let (hp, dp) = cu.alloc_host_mapped(sz.max(4)).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, format!("{e:?}")))?;
                pinned_dp = Some(dp);
                Ok(hp)
            })?
        } else {
            Gdr1Table::open(gp)?
        };
        if let Ok(sm) = std::env::var("G2048_GDR1_SMAX") {
            let cap: u64 = sm.parse().expect("G2048_GDR1_SMAX u64");
            if cap < gdr.smax { gdr.smax = cap; }
        }
        let rk = Gdr1RankerFlat::build(gdr.g, gdr.hcap);
        let nf = gdr.fams.len();
        let fam_cs: Vec<u32> = gdr.fams.iter().map(|f| f.cs as u32).collect();
        let fam_nfree: Vec<u32> = gdr.fams.iter().map(|f| f.n_free as u32).collect();
        let fam_nl: Vec<u32> = gdr.fams.iter().map(|f| f.nl as u32).collect();
        let fam_nl_core: Vec<u32> = gdr.fams.iter().map(|f| f.nl_core as u32).collect();
        let fam_fm_base: Vec<u32> = gdr.fams.iter().map(|f| f.fm_base as u32).collect();
        let mut fam_loff = Vec::with_capacity(nf * (gdr.hcap + 1));
        for f in &gdr.fams { fam_loff.extend_from_slice(&f.layer_off); }
        let (d_data, gdr_where) = if let Some(dp) = pinned_dp {
            (dp, "zero-copy host-mapped (direct stream)")
        } else if let Ok(p) = cu.try_alloc(gdr.data.len().max(4)) {
            cu.upload(p, &gdr.data)?;
            (p, "GPU VRAM")
        } else {
            let (hp, dp) = cu.alloc_host_mapped(gdr.data.len().max(4))?;
            unsafe { std::ptr::copy_nonoverlapping(gdr.data.as_ptr(), hp, gdr.data.len()); }
            (dp, "zero-copy host-mapped")
        };
        let d_hkeys = cu.alloc(gdr.hkeys.len() * 8)?; cu.upload(d_hkeys, &gdr.hkeys)?;
        let d_hvals = cu.alloc(gdr.hvals.len() * 4)?; cu.upload(d_hvals, &gdr.hvals)?;
        let d_fcs = cu.alloc(fam_cs.len() * 4)?; cu.upload(d_fcs, &fam_cs)?;
        let d_fnf = cu.alloc(fam_nfree.len() * 4)?; cu.upload(d_fnf, &fam_nfree)?;
        let d_fnl = cu.alloc(fam_nl.len() * 4)?; cu.upload(d_fnl, &fam_nl)?;
        let d_fnlc = cu.alloc(fam_nl_core.len() * 4)?; cu.upload(d_fnlc, &fam_nl_core)?;
        let d_ffm = cu.alloc(fam_fm_base.len() * 4)?; cu.upload(d_ffm, &fam_fm_base)?;
        let d_floff = cu.alloc(fam_loff.len() * 8)?; cu.upload(d_floff, &fam_loff)?;
        let d_afm = cu.alloc(gdr.arr_fm.len() * 8)?; cu.upload(d_afm, &gdr.arr_fm)?;
        let d_hs = cu.alloc(rk.hs_chunk.len() * 2)?; cu.upload(d_hs, &rk.hs_chunk)?;
        let d_idx = cu.alloc(rk.idx_chunk.len() * 4)?; cu.upload(d_idx, &rk.idx_chunk)?;
        let d_rm = cu.alloc(rk.r_m.len() * 4)?; cu.upload(d_rm, &rk.r_m)?;
        let d_rw = cu.alloc(rk.r_w.len() * 4)?; cu.upload(d_rw, &rk.r_w)?;
        let d_rto = cu.alloc(rk.r_t_off.len() * 4)?; cu.upload(d_rto, &rk.r_t_off)?;
        let d_rpo = cu.alloc(rk.r_pre_off.len() * 4)?; cu.upload(d_rpo, &rk.r_pre_off)?;
        let d_rtp = cu.alloc(rk.r_t_pool.len().max(1) * 8)?; cu.upload(d_rtp, &rk.r_t_pool)?;
        let d_rpp = cu.alloc(rk.r_pre_pool.len().max(1) * 8)?; cu.upload(d_rpp, &rk.r_pre_pool)?;
        let meta = Gdr1GpuMetaRaw {
            g: gdr.g as u32, smin: gdr.smin as u32, smax: gdr.smax as u32, nfams: nf as u32,
            hcap: gdr.hcap as u32, hmask: gdr.hmask as u32, total_arrs: gdr.arr_fm.len() as u32, all_smin: gdr.all_smin as u32,
            hkeys: d_hkeys, hvals: d_hvals, fam_cs: d_fcs, fam_nfree: d_fnf, fam_nl: d_fnl, fam_nl_core: d_fnlc,
            fam_fm_base: d_ffm, fam_loff: d_floff, arr_fm: d_afm, hs_chunk: d_hs, idx_chunk: d_idx,
            r_m: d_rm, r_w: d_rw, r_t_off: d_rto, r_pre_off: d_rpo, r_t_pool: d_rtp, r_pre_pool: d_rpp, data: d_data,
        };
        let d_meta = cu.alloc(std::mem::size_of::<Gdr1GpuMetaRaw>())?;
        cu.upload(d_meta, &[meta])?;
        println!("GDR1 boundary ({gdr_where}): {gp} ({} states, {:.2} GiB, sums {}..={})", gdr.data.len(), gdr.data.len() as f64 / (1024.0 * 1024.0 * 1024.0), gdr.smin, gdr.smax);
        d_meta
    } else {
        0u64
    };
    std::fs::create_dir_all("runs")?; std::fs::create_dir_all("weights")?;
    let mut csv = std::fs::OpenOptions::new().create(true).append(true).open(format!("runs/{name}.csv"))?;
    writeln!(csv, "secs,moves,games,avg_score,p2048,p4096,p8192,p16384,p32768,mmoves_s,restarted,restarted_32768,r_made_32768,r_died_before,corrections")?;
    let ni = n as i32;
    // G2048_BLOCK = threads per block (default 128). G2048_SHARED = bytes of shared memory asked per block. The kernel
    // does not use it: it only limits how many blocks reside on a multiprocessor (60000 = one block), and so how many
    // games are in flight at once (journal 2026-11-11).
    let blk: u32 = std::env::var("G2048_BLOCK").ok().map(|s| s.parse().unwrap()).unwrap_or(128);
    let shm: u32 = std::env::var("G2048_SHARED").ok().map(|s| s.parse().unwrap()).unwrap_or(0);
    let grid = (n as u32 + blk - 1) / blk;
    if blk != 128 || shm != 0 { println!("block {blk} shared {shm}"); }
    let t0 = Instant::now();
    let (mut total, mut last) = (0u64, 0.0f64);
    let mut last_save = 0.0;
    let mut bg: Bg = None;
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
        let el0 = t0.elapsed().as_secs_f64();
        let warming = el0 < warm;
        let learn: i32 = if warming { 0 } else { (if nolearn || el0 < warm + baseline { 0 } else { 1 }) | (if ply3.is_some() { 2 } else { 0 }) | (if fviplay { 16 } else { 0 }) | (if rank.is_some() { 32 } else { 0 }) | (if rankonly { 64 } else { 0 }) };
        let restart_p: f32 = if warming { restart_1 } else { restart_2 };
        if lam.is_some() {
            cu.launch(k, grid, blk, shm, &mut args!(dg, dw, ds, steps, alpha, dtl, dtr, dsl, dsr, ni, learn, dpool, dpn, pool_size, restart_p, pool_exp, alpha2_mult, de, da, dh))?;
        } else if has_boundary {
            cu.launch(k, grid, blk, shm, &mut args!(dg, dw, ds, steps, alpha, dtl, dtr, dsl, dsr, ni, learn, dpool, dpn, pool_size, restart_p, pool_exp, alpha2_mult, de, da, dvht, vht_mask, dgdr))?;
        } else {
            cu.launch(k, grid, blk, shm, &mut args!(dg, dw, ds, steps, alpha, dtl, dtr, dsl, dsr, ni, learn, dpool, dpn, pool_size, restart_p, pool_exp, alpha2_mult, de, da))?;
        }
        cu.sync()?;
        let el = t0.elapsed().as_secs_f64();
        if let Some(e) = ema.as_mut() {
            if e.next.is_none() && el - e.last_fold >= e.every { e.next = Some(e.first); }
            if let Some(tb) = e.next {
                let ts = Instant::now();
                let mut x = e.back.try_recv().unwrap_or_else(|_| vec![0f32; tlen]);
                cu.download(dw + ((tb - lateoff) * tlen * 4) as u64, &mut x)?;
                e.tx.send(EmaMsg::Fold(tb, x, 1.0 / (e.n + 1).min(e.window) as f32)).ok();
                e.wait += ts.elapsed().as_secs_f64();
                e.next = if tb + 1 < stages { Some(tb + 1) } else { None };
                if e.next.is_none() {
                    e.n += 1; e.last_fold = el;
                    if el - e.last_save >= e.save_every { e.tx.send(EmaMsg::Save(e.n)).ok(); e.last_save = el; eprintln!("moving average: {} folds, the GPU waited {:.1} s for them in total", e.n, e.wait); }
                }
            }
        }
        if el - last >= 5.0 {
            let mut s = [0u64; 28]; cu.download(ds, &mut s)?; cu.zero(ds, 28 * 8)?;
            total += s[18]; games_done += s[0];
            let g = s[0].max(1) as f64;
            let p = |e: usize| s[2 + e..18].iter().sum::<u64>() as f64 / g * 100.0;
            let line = format!("{:.0},{},{},{:.0},{:.2},{:.2},{:.2},{:.3},{:.4},{:.3},{},{},{},{},{}", el, total, s[0], s[1] as f64 / g,
                               p(11), p(12), p(13), p(14), p(15), s[18] as f64 / (el - last) / 1e6, s[19], s[20], s[21], s[22], s[23]);
            // a rank run adds: sum of gap, sum of adv (over the boards where the moves differ), boards with adv > T
            let line = if rank.is_some() || fvi.is_some() { format!("{line},{},{},{},{}", s[24], s[25], s[26], s[27]) } else { line };
            println!("{line}"); writeln!(csv, "{line}")?;
            if s[18] == 0 && s[19] > 1_000_000 {
                anyhow::bail!("train_gpu: detected zero-move NaN divergence (moves=0, restarted={}); aborting immediately!", s[19]);
            }
            last = el;
            if el - last_save > save_every { let ts = Instant::now(); save(&cu, dw, wlen, w64, dbl, &wpath, &head, &mut bg, &lay)?; eprintln!("save: the GPU waited {:.1} s", ts.elapsed().as_secs_f64()); last_save = el; }
            if let Some(&t) = snaps.first() { if el >= t { save(&cu, dw, wlen, w64, dbl, &format!("weights/{name}_t{t:.0}.bin"), &head, &mut bg, &lay)?; snaps.remove(0); } }
        }
    }
    save(&cu, dw, wlen, w64, dbl, &wpath, &head, &mut bg, &lay)?;
    if let Some(h) = bg.take() { h.join().ok(); }
    if let Some(e) = ema.as_mut() { e.tx.send(EmaMsg::Save(e.n)).ok(); e.tx.send(EmaMsg::Quit).ok(); if let Some(h) = e.h.take() { h.join().ok(); } }
    Ok(())
}

/// the moving average of G2048_EMA: the worker thread owns the image of the network, the main loop sends it tables
enum EmaMsg { Fold(usize, Vec<f32>, f32), Save(u64), Quit }
struct Ema { tx: std::sync::mpsc::SyncSender<EmaMsg>, back: std::sync::mpsc::Receiver<Vec<f32>>, h: Option<std::thread::JoinHandle<()>>,
             first: usize, every: f64, window: u64, save_every: f64, n: u64, next: Option<usize>, last_fold: f64, last_save: f64, wait: f64 }
/// `img` is the whole network: the tables below `lateoff` in the file layout (they never go to the device), the others
/// in the device layout. They are written in the file layout.
fn ema_worker(mut img: Vec<f32>, tlen: usize, lateoff: usize, lay: Lay, path: String, rx: std::sync::mpsc::Receiver<EmaMsg>, back: std::sync::mpsc::Sender<Vec<f32>>) {
    for m in rx {
        match m {
            EmaMsg::Fold(t, x, w) => {
                let a = &mut img[t * tlen..(t + 1) * tlen];
                if w >= 1.0 { a.copy_from_slice(&x); } else { for (ai, xi) in a.iter_mut().zip(x.iter()) { *ai += (*xi - *ai) * w; } }
                back.send(x).ok();
            }
            EmaMsg::Save(n) => {
                if std::env::var("G2048_NOSAVE").is_ok() { continue; }
                let r = (|| -> std::io::Result<()> {
                    use std::io::Write as _;
                    let mut f = std::fs::File::create(format!("{path}.tmp"))?;
                    for (t, tb) in img.chunks(tlen).enumerate() {
                        match &lay {
                            Some((o, np, ts)) if t >= lateoff => { let mut x = tb.to_vec(); g2048::net::permute_tables(&mut x, *np, *ts, o, false); for c in x.chunks(1 << 24) { f.write_all(bytes(c))?; } }
                            _ => { for c in tb.chunks(1 << 24) { f.write_all(bytes(c))?; } }
                        }
                    }
                    drop(f);
                    std::fs::rename(format!("{path}.tmp"), &path)?;
                    std::fs::write(format!("{path}.n.tmp"), n.to_string())?;
                    std::fs::rename(format!("{path}.n.tmp"), format!("{path}.n"))
                })();
                if let Err(e) = r { eprintln!("save of the moving average {path} failed: {e}"); }
            }
            EmaMsg::Quit => break,
        }
    }
}

type Bg = Option<std::thread::JoinHandle<()>>;
fn bytes(x: &[f32]) -> &[u8] { unsafe { std::slice::from_raw_parts(x.as_ptr() as *const u8, x.len() * 4) } }

/// the device layout of the tables: (orders, np, ts), None = the file layout
type Lay = Option<(Vec<Vec<usize>>, usize, usize)>;

fn save(cu: &Cuda, dw: u64, wlen: usize, w64: bool, dbl: bool, path: &str, head: &[f32], bg: &mut Bg, lay: &Lay) -> anyhow::Result<()> {
    // G2048_NOSAVE: speed measurements write nothing.
    if std::env::var("G2048_NOSAVE").is_ok() { return Ok(()); }
    // The GPU waits only for the copy to the host. The file is written by a thread, in large blocks, while training
    // goes on (2026-11-11: the old save wrote 1.4 billion values one at a time and the GPU sat idle about 20 s).
    // One buffer of the device's own type at a time: a save first waits for the previous write to end, so two
    // buffers never sit in memory together (journal 2026-11-10).
    if let Some(h) = bg.take() { h.join().ok(); }
    let m = if dbl { 2 } else { 1 };
    let (w8, mut w4): (Vec<f64>, Vec<f32>) = if w64 { let mut w = vec![0f64; m * wlen]; cu.download(dw, &mut w)?; (w, Vec::new()) }
                                             else { let mut w = vec![0f32; m * wlen]; cu.download(dw, &mut w)?; (Vec::new(), w) };
    let (path, head, lay) = (path.to_string(), head.to_vec(), lay.clone());
    *bg = Some(std::thread::spawn(move || {
        // back to the file layout (G2048_LOWDIGIT), off the main loop
        if let Some((o, np, ts)) = &lay { g2048::net::permute_tables(&mut w4, *np, *ts, o, false); }
        let r = (|| -> std::io::Result<()> {
            use std::io::Write as _;
            let mut f = std::fs::File::create(format!("{path}.tmp"))?;
            // G2048_LATEONLY: the first table never went to the device, it is written back as it was read
            f.write_all(bytes(&head))?;
            if !w64 && !dbl { for c in w4.chunks(1 << 24) { f.write_all(bytes(c))?; } }
            else {
                let at = |i: usize| if w64 { w8[i] } else { w4[i] as f64 };
                let mut buf = vec![0f32; 1 << 20];
                let mut i = 0;
                while i < wlen {
                    let n = (wlen - i).min(buf.len());
                    // with double learning the saved network is the average of the two copies
                    for j in 0..n { buf[j] = (if dbl { 0.5 * (at(i + j) + at(wlen + i + j)) } else { at(i + j) }) as f32; }
                    f.write_all(bytes(&buf[..n]))?; i += n;
                }
            }
            drop(f);
            std::fs::rename(format!("{path}.tmp"), &path)
        })();
        if let Err(e) = r { eprintln!("save of {path} failed: {e}"); }
    }));
    Ok(())
}
