//! fastgpu: the GPU side of a move server for the 3-ply network search (speed agent, 2026-11-17, SPEED.md "GPU for the
//! network search"). It is src/gpuleaf.rs with three changes:
//!   - the kernel gets G2048_TMAP (gpuleaf passes only G2048_SUMSPLIT and G2048_TIGHT, so with a network that uses TMAP,
//!     such as f94, it read other tables than src/net.rs);
//!   - the weights go to the GPU straight from the network's buffer (no second copy of 5.9 GB in memory);
//!   - one request may hold the chance nodes of thousands of games (the buffers grow as needed).
//! `eval(1, nodes)` returns for each afterstate the value of its last chance layer, the same f32 as Search::flast
//! (checked bit for bit by src/bin/gpucheck.rs). `eval(0, boards)` returns Net::v.
use crate::{args, cuda::Cuda, net::Net};
const SORT_DEFAULT: &str = "569a";
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

type Req = (usize, Vec<u64>, Sender<Vec<f32>>);
/// the request kind and the words per node of the flight's requests: kind 2 (afterstate, freeze word), or with G2048_CARDTREE=1 kind 3
/// (roots as quads, src/cardtree.rs)
fn wire() -> (usize, usize) { if crate::cardtree::cardtree() { (3, crate::cardtree::QUAD) } else { (2, 2) } }
pub struct GpuNodes { tx: Mutex<Sender<Req>> }
struct Borrowed(*const f32, usize, u32);
unsafe impl Send for Borrowed {}

impl GpuNodes {
    /// compile the kernels and load the weights of `net` on the GPU. Returns when the weights are there: the borrow of
    /// `net` ends with this call.
    pub fn start(net: &Net, net_name: &str) -> anyhow::Result<Self> { Self::start_folded(net, net_name, 63) }
    /// `start` for a network whose weights were relabelled in memory (weight i at i ^ (i >> sh), SPEED.md "Ready to
    /// merge" item 6): the GPU gets them back in file order, which is the order its kernels index. sh = 63: file order.
    pub fn start_folded(net: &Net, net_name: &str, sh: u32) -> anyhow::Result<Self> {
        let (tx, rx) = channel::<Req>();
        // G2048_FAKEGPU=1 (speed agent's check, 2026-11-20): no card; a thread answers every request on the CPU with Search::after_v
        // at depth 1 (the CPU's own flast_g) under each node's freeze. It checks the whole flight on the CPU except the kernels.
        // The network must outlive the flight (luck keeps it for the whole run).
        if std::env::var("G2048_FAKEGPU").map_or(false, |v| v == "1") {
            struct NetPtr(*const Net); unsafe impl Send for NetPtr {}
            let np = NetPtr(net as *const Net);
            std::thread::spawn(move || { let np = np; let net: &Net = unsafe { &*np.0 }; let tb = crate::board::Tables::new(); let s = crate::search::Search::new(net, &tb);
                while let Ok((kind, boards, rtx)) = rx.recv() { let tserve = Instant::now();
                    let v: Vec<f32> = match kind { 0 => boards.iter().map(|&b| net.v(b)).collect(),
                        3 => { let q: Vec<[u64; 4]> = boards.chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
                            crate::cardtree::tree_walk(&tb, &q, &mut |pairs: &[(u64, u64)]| pairs.iter().map(|&(a, w)| { crate::search::FREEZE.with(|f| f.set(crate::cardtree::fz_of(w))); s.after_v(a, 2, 1) }).collect()) },
                        _ => { let pairs: Vec<(u64, u64)> = if kind == 2 { boards.chunks(2).map(|c| (c[0], c[1])).collect() } else { boards.iter().map(|&a| (a, 0)).collect() };
                            pairs.iter().map(|&(a, w)| { let fz = if w == 0 { (0, 0) } else { ((0..16).fold(0u64, |m, i| m | (((w >> i) & 1) * 0xF) << (4 * i)), (w >> 32) as u32) };
                                crate::search::FREEZE.with(|f| f.set(fz)); s.after_v(a, 2, 1) }).collect() } };
                    let _ = rtx.send(v); SERVE_NS.fetch_add(tserve.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed); } });
            return Ok(GpuNodes { tx: Mutex::new(tx) });
        }
        let (ready_tx, ready_rx) = channel::<anyhow::Result<()>>();
        let w = Borrowed(net.w.as_ptr(), net.w.len(), sh); let stages = net.stages;
        let pats: Vec<String> = crate::net::patterns(net_name).iter().map(|s| s.to_string()).collect();
        std::thread::spawn(move || { let w = w; if let Err(e) = serve(w, stages, pats, rx, &ready_tx) { let _ = ready_tx.send(Err(e)); } });
        ready_rx.recv()??;
        Ok(GpuNodes { tx: Mutex::new(tx) })
    }
    /// values of the boards, in order: kind 0 = V(a), kind 1 = the value of the chance node of depth 1 (Search::flast)
    pub fn eval(&self, kind: usize, boards: Vec<u64>) -> Vec<f32> {
        if boards.is_empty() { return vec![]; }
        self.send(kind, boards).recv().unwrap()
    }
    /// `eval` without the wait: the reply comes on the returned channel (v22, par_games with groups in turn)
    pub fn send(&self, kind: usize, boards: Vec<u64>) -> Receiver<Vec<f32>> {
        let (rtx, rrx) = channel();
        { use std::sync::atomic::Ordering::Relaxed; TCAP_SUM.fetch_add(TCAP.load(Relaxed), Relaxed); TCAP_N.fetch_add(1, Relaxed); }
        self.tx.lock().unwrap().send((kind, boards, rtx)).unwrap();
        rrx
    }
}

/// G2048_GPUPROF=1: the time of every step of a request, with a wait for the GPU after each (ns): collect, upload, zero, insert,
/// value, combine, download, send; then requests, nodes, slots of the hash table
/// v22: nanoseconds the server spends on requests, from taking the first of a lap to the last reply (the card's chain and the
/// server's own steps). It replaces the sum of the workers' waits, which overlap.
pub static SERVE_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// the count words of the card walk (kernels/cardtree.cu)
const CTW: usize = 20;
fn cardexp() -> bool { static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *V.get_or_init(|| std::env::var("G2048_CARDEXP").map_or(true, |v| v != "0")) }
/// G2048_CARDTREE=2: card requests, roots, main nodes, depth-1 nodes
pub static CTSTAT: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];
/// G2048_LEAFTT: leaves valued (f94 read), leaves taken from the previous generation, generation swaps, leaves looked up
pub static TTSTAT: [std::sync::atomic::AtomicU64; 6] = [const { std::sync::atomic::AtomicU64::new(0) }; 6];
pub static TTHIST: [std::sync::atomic::AtomicU64; 16] = [const { std::sync::atomic::AtomicU64::new(0) }; 16];
static TTLAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn tt_report() -> String { let t: Vec<f64> = TTSTAT.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed) as f64).collect(); if t[3] == 0.0 { return String::new(); }
    format!(" | leaf cache: {:.0} leaves looked up, {:.1}% valued, {:.1}% from the previous generation, {:.1}% from the current one, {:.0} swaps", t[3], 100.0 * t[0] / t[3], 100.0 * t[1] / t[3], 100.0 * (t[3] - t[0] - t[1]) / t[3], t[2])
    + &format!(", {:.0} inserts per request over {:.0} requests", t[4] / t[5].max(1.0), t[5])
    + &{ let h: Vec<u64> = TTHIST.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed)).collect(); if h.iter().sum::<u64>() == 0 { String::new() } else {
        format!(", hits by request distance (1, 2-3, 4-7, ...): {}", h[1..].iter().map(|x| format!("{:.2}%", 100.0 * *x as f64 / t[3])).collect::<Vec<_>>().join(" ")) } } }
pub static GPROF: [std::sync::atomic::AtomicU64; 16] = [const { std::sync::atomic::AtomicU64::new(0) }; 16];
fn serve(w: Borrowed, stages: usize, pats: Vec<String>, rx: Receiver<Req>, ready: &Sender<anyhow::Result<()>>) -> anyhow::Result<()> {
    let cu = Cuda::open()?;
    // how the server thread waits for the card (2026-11-19 22:10). The driver's default (auto: spin, then yield) polls the
    // clock while it spins; on this machine the clock source is hpet, so each read is a system call, and the spinning
    // thread takes a hardware thread from the games. G2048_CUSCHED = block (the default since 2026-11-19 22:50: rung 3 at
    // --cprob 0.05 on two cores, 36.0 and 37.7 s against 34.5 and 36.2 with the driver's own mode, system time 2.0 s against
    // 20.6, CPU time 65 s against 92) | auto (the driver's own mode) | yield | spin.
    {   let m = std::env::var("G2048_CUSCHED").unwrap_or_else(|_| "block".into());
        let f: u32 = match m.as_str() { "spin" => 1, "yield" => 2, "block" => 4, "auto" => 0, _ => anyhow::bail!("G2048_CUSCHED: auto, spin, yield or block") };
        unsafe { let lib = libloading::Library::new("libcuda.so.1")?;
            let set: libloading::Symbol<unsafe extern "C" fn(u32) -> i32> = lib.get(b"cuCtxSetFlags")?;
            let r = set(f); if r != 0 { anyhow::bail!("cuCtxSetFlags({f}) failed: {r}"); } std::mem::forget(lib); }
    }
    let src = include_str!("../kernels/td.cu").replace("#include \"board.cuh\"", include_str!("../kernels/board.cuh")) + crate::repr_far::FAR_CU + include_str!("../kernels/fastleaf.cu") + include_str!("../kernels/cardtree.cu");
    let ts = pats[0].len();
    let cells: Vec<String> = pats.iter().flat_map(|p| p.chars().map(|c| c.to_digit(16).unwrap().to_string())).collect();
    let mut opts = vec![format!("-DTS={ts}"), format!("-DNP={}", pats.len()), format!("-DPATS={{{}}}", cells.join(",")),
                format!("-DSTAGES={stages}"), "-DLOADW=__ldg".into(),
                // no fused multiply-add: the CPU computes sum + p * best with two roundings, and so must the kernel
                // (with the compiler's default, 109 of 60,797 chance nodes differed from the CPU in the last bit)
                "-fmad=false".into()];
    // the choice of the table: the same three environment variables as src/net.rs and gpu_eval
    if let Ok(v) = std::env::var("G2048_SUMSPLIT") { opts.push(format!("-DSUMSPLIT={v}")); }
    if let Ok(v) = std::env::var("G2048_TIGHT") { opts.push(format!("-DTIGHT={v}")); }
    if let Ok(v) = std::env::var("G2048_TMAP") { opts.push(format!("-DTMAP={v}")); }
    { let lm = crate::search::maxlam(); if lm != 0.0 { opts.push(format!("-DMAXLAM=({lm:?})")); let lo = crate::search::maxlamlo(); if lo != 0 { opts.push(format!("-DMAXLAMLO={lo}ull")); } } }   // G2048_MAXLAM
    // G2048_LEAFFAR (repr_far::FAR_CU): the far-row term on the leaves of the card, the same bits as search::lv; unset: LEAF(W, x) is value(W, x)
    if let Some(v) = crate::repr_far::far_opts() { opts.extend(v); }
    let o: Vec<&str> = opts.iter().map(|s| s.as_str()).collect();
    let ks = cu.compile(&src, &["leaf_values", "chance1_values", "ch_insert", "ch_value", "ch_combine", "ch_pack", "ch_value_packed", "ch_insert_o", "ch_value_o", "ch_combine_o", "ch_insert_p", "ch_value_p", "ch_combine_p", "ch_insert_q", "ch_hist", "ch_scan_a", "ch_scan_b", "ch_scatter", "ch_ecnt", "ch_elist", "ch_insert_c", "ch_insert_cz", "ct_roots", "ct_ecnt", "ct_elist", "ct_expand", "ct_combine", "ct_answer", "ct_rehash", "ct_copy32", "ch_value_pt"], &o)?;
    let ws = unsafe { std::slice::from_raw_parts(w.0, w.1) };
    // G2048_GPUW=HANDLE (data agent, src/repr_gpushare.rs, off by default): the weights are a copy on the card that a
    // server process holds for several players (CUDA IPC), checked against the network bit for bit, so no upload here
    let shared = crate::repr_gpushare::shared_weights(&cu, ws, w.2)?;
    let dw = match shared { Some(p) => p, None => cu.alloc(w.1 * 4)? };
    if shared.is_some() {} else if w.2 >= 63 { cu.upload(dw, ws)?; } else {
        // relabelled in memory: one pattern block (2^24 weights) at a time back to file order
        let n = 1usize << 24; let mut tmp = vec![0f32; n];
        for (k, blk) in ws.chunks(n).enumerate() { for i in 0..blk.len() { tmp[i] = blk[i ^ (i >> w.2)]; } cu.upload(dw + (k * n * 4) as u64, &tmp[..blk.len()])?; } }
    let mut cap = 1usize << 20;
    let (mut db, mut dv) = (cu.alloc(cap * 8)?, cu.alloc(cap * 4)?); let mut dfz = 0u64;
    let dedup = std::env::var("G2048_GPUDEDUP").map_or(true, |v| v != "0");
    let (mut hcap, mut dk, mut dhv, mut dlist) = (0usize, 0u64, 0u64, 0u64);
    // the packed value kernel (kernels/fastleaf.cu); G2048_GPUPACK=0: the kernel over the whole hash table, as before 2026-11-19
    let pack = std::env::var("G2048_GPUPACK").map_or(false, |v| v == "1"); let dcount = cu.alloc(8)?;
    // the leaves valued in the order of the request (kernels/fastleaf.cu). G2048_GPUORDER: 4 (default since 2026-11-20) = as 3 with
    // the insert by (node, empty cell, tile) threads from a list of the empty cells built on the card (ch_ecnt, ch_scan_a, ch_scan_b,
    // ch_elist, ch_insert_c: 0.46 of the time of ch_insert_q on dumped requests); 3 = as 2 with the insert by
    // (node, tile) threads (ch_insert_q); 2 = from a dense list written
    // by the insert, rewards noted for the combine (ch_insert_p); 1 = by the slots noted per candidate (ch_insert_o); 0 = in the
    // order of the hash table, as before 2026-11-19
    let ord: u32 = std::env::var("G2048_GPUORDER").ok().and_then(|v| v.parse().ok()).unwrap_or(4); let order = ord == 1;
    let (mut ecap, mut dcnt, mut del) = (0usize, 0u64, 0u64); let dtot2 = cu.alloc(1024 * 4)?;
    let (mut mcap, mut dmine, mut drew, mut dlp) = (0usize, 0u64, 0u64, 0u64);
    // G2048_GPUSORT (speed agent, 2026-11-20): the leaf list in the bucket order of the tiles of the cells G2048_GPUSORT names (hex
    // digits, the first cell highest, 3 to 5 cells; default 569a, the centre) before the value kernel (kernels/fastleaf.cu ch_hist,
    // ch_scan_a, ch_scan_b, ch_scatter); 0 = the order of the insert, as before. 4567 is the order of v10.
    let sortc = std::env::var("G2048_GPUSORT").unwrap_or_else(|_| SORT_DEFAULT.into());
    let cells: Vec<u32> = if sortc == "0" { vec![] } else { sortc.chars().map(|c| c.to_digit(16).expect("G2048_GPUSORT: hex digits")).collect() };
    assert!(cells.is_empty() || (3..=5).contains(&cells.len()), "G2048_GPUSORT: 0, or 3 to 5 cells");
    let sortb = 4 * cells.len() as u32; let spec: u32 = cells.iter().enumerate().fold(cells.len() as u32, |s, (q, &c)| s | (c << (4 + 4 * q)));
    let dhist = if sortb > 0 { cu.alloc((1usize << sortb).max(1024) * 4)? } else { 0 }; let dtot = if sortb > 0 { cu.alloc(1024 * 4)? } else { 0 }; let mut dlp2 = 0u64;
    let chunk: usize = std::env::var("G2048_GPUCHUNK").ok().and_then(|v| v.parse().ok()).unwrap_or(1 << 18);
    ready.send(Ok(())).unwrap();
    let prof = std::env::var("G2048_GPUPROF").is_ok(); let mut tp = Instant::now(); let mut dumpn = 0u64; let mut nodedumpn = 0u64;
    // G2048_GPUPROF=2 (speed agent, 2026-11-20): the steps are timed on the card with events (cuEventRecord between the steps,
    // cuEventElapsedTime once the request is answered) instead of a sync after each step: a sync made the server thread sleep and
    // added about 0.5 ms to the step it followed. A step's time is then the card's timeline from the previous mark, idle included.
    let evprof = std::env::var("G2048_GPUPROF").map_or(false, |v| v == "2");
    let culib3 = unsafe { libloading::Library::new("libcuda.so.1")? };
    let ev_create: libloading::Symbol<unsafe extern "C" fn(*mut *mut std::ffi::c_void, u32) -> i32> = unsafe { culib3.get(b"cuEventCreate")? };
    let ev_record: libloading::Symbol<unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void) -> i32> = unsafe { culib3.get(b"cuEventRecord")? };
    let ev_sync: libloading::Symbol<unsafe extern "C" fn(*mut std::ffi::c_void) -> i32> = unsafe { culib3.get(b"cuEventSynchronize")? };
    let ev_elapsed: libloading::Symbol<unsafe extern "C" fn(*mut f32, *mut std::ffi::c_void, *mut std::ffi::c_void) -> i32> = unsafe { culib3.get(b"cuEventElapsedTime")? };
    const NEV: usize = 64; let mut evs = [std::ptr::null_mut::<std::ffi::c_void>(); NEV]; let mut evstep = [0usize; NEV]; let mut nev = 0usize;
    if evprof { for e in evs.iter_mut() { let r = unsafe { ev_create(e, 0) }; if r != 0 { anyhow::bail!("cuEventCreate failed: {r}"); } } }
    // the marks of a request are summed when it is answered, or when the marks run out
    macro_rules! evflush { () => { if evprof && nev > 1 { unsafe { ev_sync(evs[nev - 1]); }
        for q in 1..nev { let mut ms = 0f32; unsafe { ev_elapsed(&mut ms, evs[q - 1], evs[q]); } GPROF[evstep[q]].fetch_add((ms as f64 * 1e6) as u64, std::sync::atomic::Ordering::Relaxed); }
        evs.swap(0, nev - 1); nev = 1; } } }
    macro_rules! lap { ($i:expr) => { if evprof { if nev == NEV { evflush!(); } unsafe { ev_record(evs[nev], std::ptr::null_mut()); } evstep[nev] = $i; nev += 1; }
        else if prof { cu.sync()?; GPROF[$i].fetch_add(tp.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed); tp = Instant::now(); } } }
    let ctab = crate::board::Tables::new();   // the server's own move tables for kind 3
    // G2048_CARDTREE=2 (kernels/cardtree.cu): the table, the main list (depth 2 and more), the depth-1 list, the counts (main, depth 1, error)
    let cardk = crate::cardtree::cardmode() == 2;
    let (mut ctsize, mut ctst, mut ctk0, mut ctk1, mut ctk2, mut ctix) = (0usize, 0u64, 0u64, 0u64, 0u64, 0u64);
    let (mut ctmcap, mut ctla, mut ctlfw, mut ctlp, mut ctlcp, mut ctval, mut ctlv) = (0usize, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let (mut ct1cap, mut ctl1a, mut ctl1fw, mut ctv1) = (0usize, 0u64, 0u64, 0u64);
    let (mut ctqcap, mut ctq, mut ctrid, mut ctout) = (0usize, 0u64, 0u64, 0u64);
    let ctcnt = cu.alloc(CTW * 4)?; let ctcnt_err = ctcnt + 8;
    // G2048_LEAFTT=BITS (speed idea 2 of round 3, kernels/fastleaf.cu ch_value_pt): two generations of leaf values kept across requests
    let ttbits: u32 = std::env::var("G2048_LEAFTT").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    assert!(ttbits == 0 || (12..=24).contains(&ttbits), "G2048_LEAFTT: 12 to 24 bits");
    let (mut ttk, mut ttv, mut tto, mut ttov, ttcnt) = if ttbits > 0 { let n = 1usize << ttbits;
        let r = (cu.alloc(n * 8)?, cu.alloc(n * 4)?, cu.alloc(n * 8)?, cu.alloc(n * 4)?, cu.alloc(16)?); cu.zero(r.0, n * 8)?; cu.zero(r.2, n * 8)?; cu.zero(r.4, 16)?; r } else { (0, 0, 0, 0, 0) };
    let (ttmask, ttlim) = (((1u64 << ttbits) - 1) as u32, if ttbits > 0 { 1u32 << (ttbits - 1) } else { 0 });
    // G2048_LEAFTTHIST=1: the request number of each slot, for the hit histogram by request distance (ccnt grows to 24 words)
    let tthist = ttbits > 0 && std::env::var("G2048_LEAFTTHIST").map_or(false, |v| v == "1");
    let (mut ttst, mut ttost) = if tthist { (cu.alloc(4usize << ttbits)?, cu.alloc(4usize << ttbits)?) } else { (0u64, 0u64) };
    let ttcnt = if tthist { cu.free(ttcnt); let p = cu.alloc(24 * 4)?; cu.zero(p, 24 * 4)?; p } else { ttcnt };
    let mut ttreq: u32 = 1;
    while let Ok(first) = rx.recv() { if prof { tp = Instant::now(); } let tserve = Instant::now();
        if evprof { unsafe { ev_record(evs[0], std::ptr::null_mut()); } nev = 1; }
        let mut reqs = vec![first];
        while let Ok(r) = rx.try_recv() { reqs.push(r); }
        // kind 3 (G2048_CARDTREE=1, src/cardtree.rs): roots. Step 1 of the card walk: the down pass and the up pass run here on the server
        // thread, and the depth-1 nodes go through the card's chain as one more request of kind 2 (the same kernels, the same values)
        let k3: Vec<Req> = { let (a, b): (Vec<Req>, Vec<Req>) = reqs.into_iter().partition(|r| r.0 == 3); reqs = b; a };
        let mut k3w: Option<(crate::cardtree::Tree, Receiver<Vec<f32>>)> = None;
        if cardk && !k3.is_empty() {
            let q: Vec<u64> = k3.iter().flat_map(|r| r.1.iter().copied()).collect(); let nr = q.len() / 4;
            let rd: Vec<u32> = q.chunks(4).map(|c| crate::cardtree::cut((c[1] & 0xFF) as u32, f32::from_bits((c[1] >> 32) as u32), f32::from_bits(c[3] as u32))).collect();
            let dmax = *rd.iter().max().unwrap() as usize; assert!(dmax <= 7, "G2048_CARDTREE=2: depth 8 or more");
            if nr > ctqcap { if ctqcap > 0 { cu.free(ctq); cu.free(ctrid); cu.free(ctout); } ctqcap = nr.next_power_of_two(); ctq = cu.alloc(ctqcap * 32)?; ctrid = cu.alloc(ctqcap * 4)?; ctout = cu.alloc(ctqcap * 4)?; }
            cu.upload(ctq, &q)?; cu.zero(ctcnt, CTW * 4)?; if ctsize > 0 { cu.zero(ctst, ctsize * 4)?; }
            // room for madd more main nodes, add1 more depth-1 nodes, tadd more nodes in all, given the counts c: the table at most
            // half full; the main list and its level lists (8 of ctmcap ids) and the depth-1 list grown by copy
            macro_rules! ct_room { ($c:expr, $madd:expr, $add1:expr, $tadd:expr) => {{ let c: &[u32; CTW] = $c; let (cm, c1) = (c[0] as usize, c[1] as usize);
                let need = 2 * (cm + c1 + $tadd);
                if need > ctsize { let ns = need.next_power_of_two().max(1 << 16); let (st, k0, k1, k2, ix) = (cu.alloc(ns * 4)?, cu.alloc(ns * 8)?, cu.alloc(ns * 8)?, cu.alloc(ns * 8)?, cu.alloc(ns * 4)?);
                    cu.zero(st, ns * 4)?; let nm = (ns - 1) as u32;
                    if ctsize > 0 { let os = ctsize as u32; cu.launch(&ks[28], ((ctsize + 127) / 128) as u32, 128, 0, &mut args!(ctst, ctk0, ctk1, ctk2, ctix, os, st, k0, k1, k2, ix, nm))?;
                        cu.free(ctst); cu.free(ctk0); cu.free(ctk1); cu.free(ctk2); cu.free(ctix); }
                    ctsize = ns; ctst = st; ctk0 = k0; ctk1 = k1; ctk2 = k2; ctix = ix; }
                if cm + $madd > ctmcap { let nc = (cm + $madd).next_power_of_two().max(1 << 12); let (a, fw, p, cp, v, lv) = (cu.alloc(nc * 8)?, cu.alloc(nc * 8)?, cu.alloc(nc * 4)?, cu.alloc(nc * 4)?, cu.alloc(nc * 4)?, cu.alloc(8 * nc * 4)?);
                    if cm > 0 { let (w2, w1) = ((2 * cm) as u32, cm as u32); let (g2, g1) = (((2 * cm + 127) / 128) as u32, ((cm + 127) / 128) as u32);
                        cu.launch(&ks[29], g2, 128, 0, &mut args!(ctla, a, w2))?; cu.launch(&ks[29], g2, 128, 0, &mut args!(ctlfw, fw, w2))?;
                        cu.launch(&ks[29], g1, 128, 0, &mut args!(ctlp, p, w1))?; cu.launch(&ks[29], g1, 128, 0, &mut args!(ctlcp, cp, w1))?;
                        for d in 0..8usize { let k = c[12 + d]; if k > 0 { let g = ((k as usize + 127) / 128) as u32; let (src, dst) = (ctlv + (d * ctmcap * 4) as u64, lv + (d * nc * 4) as u64);
                            cu.launch(&ks[29], g, 128, 0, &mut args!(src, dst, k))?; } } }
                    if ctmcap > 0 { cu.free(ctla); cu.free(ctlfw); cu.free(ctlp); cu.free(ctlcp); cu.free(ctval); cu.free(ctlv); }
                    ctmcap = nc; ctla = a; ctlfw = fw; ctlp = p; ctlcp = cp; ctval = v; ctlv = lv; }
                if c1 + $add1 > ct1cap { let nc = (c1 + $add1).next_power_of_two().max(1 << 12); let (a, fw, v) = (cu.alloc(nc * 8)?, cu.alloc(nc * 8)?, cu.alloc(nc * 4)?);
                    if c1 > 0 { let w2 = (2 * c1) as u32; let g2 = ((2 * c1 + 127) / 128) as u32; cu.launch(&ks[29], g2, 128, 0, &mut args!(ctl1a, a, w2))?; cu.launch(&ks[29], g2, 128, 0, &mut args!(ctl1fw, fw, w2))?; }
                    if ct1cap > 0 { cu.free(ctl1a); cu.free(ctl1fw); cu.free(ctv1); }
                    ct1cap = nc; ctl1a = a; ctl1fw = fw; ctv1 = v; } }} }
            // the empty-cell list of n nodes (ids in lvd, or la[start ..] when lvd is 0) with e entries known: offsets in dcnt, entries in del
            macro_rules! ct_elist { ($b:expr, $lvd:expr, $start:expr, $n:expr) => {{ let (b, lvd, st0, n) = ($b, $lvd, $start as u32, $n); let ni = n as i32; let pn = (n + 1023) / 1024 * 1024;
                assert!(pn / 1024 <= 1024, "G2048_CARDTREE=2: more than 2^20 nodes in one level");
                if pn > ecap { if ecap > 0 { cu.free(dcnt); cu.free(del); } ecap = pn.next_power_of_two(); dcnt = cu.alloc(ecap * 4)?; del = cu.alloc(ecap * 16 * 4)?; }
                cu.zero(dcnt, pn * 4)?; let gn = ((n + 127) / 128) as u32;
                cu.launch(&ks[23], gn, 128, 0, &mut args!(b, lvd, st0, ni, dcnt))?;
                cu.launch(&ks[15], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?; cu.launch(&ks[16], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?;
                cu.launch(&ks[24], gn, 128, 0, &mut args!(b, lvd, st0, ni, dcnt, del))?; }} }
            let ni = nr as i32; let mut c = [0u32; CTW];
            // every root at once (their ids go to the level lists), then one read of the counts per level
            ct_room!(&c, nr, nr, nr); let (ds, mk, lvc) = (0u32, (ctsize - 1) as u32, ctmcap as u32);
            cu.launch(&ks[22], ((nr + 127) / 128) as u32, 128, 0, &mut args!(ctq, ni, ds, ctrid, ctst, ctk0, ctk1, ctk2, ctix, mk, ctla, ctlfw, ctlp, ctlcp, ctl1a, ctl1fw, ctcnt, ctcnt_err, ctlv, lvc))?;
            let mut nlev = vec![0usize; dmax + 1];
            for d in (2..=dmax).rev() {
                cu.download(ctcnt, &mut c)?; let n = c[12 + d] as usize; nlev[d] = n; if n == 0 { continue; }
                let e = c[4 + d] as usize; let b = 8 * e; ct_room!(&c, b, b, b);
                let lvd = ctlv + (d * ctmcap * 4) as u64; ct_elist!(ctla, lvd, 0, n);
                let (ds, ne2, mk, lvc) = (d as u32, (2 * e) as i32, (ctsize - 1) as u32, ctmcap as u32);
                if ne2 > 0 { cu.launch(&ks[25], ((ne2 as usize + 127) / 128) as u32, 128, 0, &mut args!(lvd, del, ne2, ds, ctst, ctk0, ctk1, ctk2, ctix, mk, ctla, ctlfw, ctlp, ctlcp, ctl1a, ctl1fw, ctcnt, ctcnt_err, ctlv, lvc))?; } }
            cu.download(ctcnt, &mut c)?; assert!(c[2] == 0, "G2048_CARDTREE=2: card walk error {} (1 no key, 2 table full)", c[2]);
            let (n1, e1) = (c[1] as usize, c[3] as usize); if prof { GPROF[8].fetch_add(1, std::sync::atomic::Ordering::Relaxed); GPROF[9].fetch_add(n1 as u64, std::sync::atomic::Ordering::Relaxed); }
            // the depth-1 nodes through the chain of kind 2 (G2048_GPUORDER 4 with the freeze), in parts; the empty cells of the whole list
            // bound those of a part (exact with one part)
            let mut off = 0usize;
            while off < n1 { let n = (n1 - off).min(chunk); let (b, fzp, outp) = (ctl1a + (off * 8) as u64, ctl1fw + (off * 8) as u64, ctv1 + (off * 4) as u64); let ni = n as i32;
                ct_elist!(b, 0u64, 0, n);
                // the entries of the part: the count of the whole list when it is one part, else the scan's block totals (one read)
                let e = if n == n1 { e1 } else { let pn = (n + 1023) / 1024 * 1024; let mut tot = vec![0u32; pn / 1024]; cu.download(dtot2, &mut tot)?; tot.iter().map(|&x| x as usize).sum() };
                let cand = 8 * e; let size = (cand + 1).next_power_of_two().max(1 << 16);
                if size > hcap { if hcap > 0 { cu.free(dk); cu.free(dhv); if dlist != 0 { cu.free(dlist); } } hcap = size; dk = cu.alloc(size * 8)?; dhv = cu.alloc(size * 4)?; dlist = if pack { cu.alloc(size * 4)? } else { 0 }; }
                cu.zero(dk, size * 8)?; let mask = (size - 1) as u32;
                if n > mcap { if mcap > 0 { cu.free(dmine); cu.free(drew); cu.free(dlp); } mcap = n.next_power_of_two();
                    dmine = cu.alloc(mcap * 128 * 4)?; drew = cu.alloc(mcap * 128 * 4)?; dlp = cu.alloc(mcap * 128 * 4)?;
                    if sortb > 0 { if dlp2 != 0 { cu.free(dlp2); } dlp2 = cu.alloc(mcap * 128 * 4)?; } }
                cu.zero(dcount, 8)?;
                let ne2 = (2 * e) as i32;
                if ne2 > 0 { cu.launch(&ks[21], ((ne2 as usize + 127) / 128) as u32, 128, 0, &mut args!(b, del, ne2, dk, mask, dmine, drew, dlp, dcount, fzp))?; }
                let gc = ((cand + 127) / 128).max(1) as u32;
                if sortb > 0 { let nb = (1usize << sortb).max(1024); let nbl = (nb / 1024) as u32;
                    cu.zero(dhist, nb * 4)?; cu.launch(&ks[14], gc, 128, 0, &mut args!(dk, dlp, dcount, dhist, spec))?;
                    cu.launch(&ks[15], nbl, 1024, 0, &mut args!(dhist, dtot))?; cu.launch(&ks[16], nbl, 1024, 0, &mut args!(dhist, dtot))?;
                    cu.launch(&ks[17], gc, 128, 0, &mut args!(dk, dlp, dcount, dhist, spec, dlp2))?;
                    if ttbits > 0 { cu.launch(&ks[30], gc, 128, 0, &mut args!(dw, dk, dhv, dlp2, dcount, ttk, ttv, tto, ttov, ttmask, ttcnt, ttlim, ttst, ttost, ttreq))?; } else { cu.launch(&ks[11], gc, 128, 0, &mut args!(dw, dk, dhv, dlp2, dcount))?; } }
                else if ttbits > 0 { cu.launch(&ks[30], gc, 128, 0, &mut args!(dw, dk, dhv, dlp, dcount, ttk, ttv, tto, ttov, ttmask, ttcnt, ttlim, ttst, ttost, ttreq))?; } else { cu.launch(&ks[11], gc, 128, 0, &mut args!(dw, dk, dhv, dlp, dcount))?; }
                cu.launch(&ks[12], ((n + 127) / 128) as u32, 128, 0, &mut args!(dw, b, outp, ni, dhv, dmine, drew))?;
                off += n; }
            // the up pass, level 2 first; then the roots
            for d in 2..=dmax { let n = nlev[d]; if n == 0 { continue; } let (lvd, ni, ds, mk) = (ctlv + (d * ctmcap * 4) as u64, n as i32, d as u32, (ctsize - 1) as u32);
                cu.launch(&ks[26], ((n + 127) / 128) as u32, 128, 0, &mut args!(lvd, ni, ds, ctst, ctk0, ctk1, ctk2, ctix, mk, ctla, ctlfw, ctlp, ctlcp, ctval, ctv1, ctcnt_err))?; }
            cu.launch(&ks[27], ((nr + 127) / 128) as u32, 128, 0, &mut args!(ctrid, ni, ctval, ctv1, ctout))?;
            let mut v = vec![0f32; nr]; cu.download(ctout, &mut v)?;
            let mut c2 = [0u32; 4]; cu.download(ctcnt, &mut c2)?; assert!(c2[2] == 0, "G2048_CARDTREE=2: card walk error {} (4 a child not found)", c2[2]);
            CTSTAT[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed); CTSTAT[1].fetch_add(nr as u64, std::sync::atomic::Ordering::Relaxed); CTSTAT[2].fetch_add(c[0] as u64, std::sync::atomic::Ordering::Relaxed); CTSTAT[3].fetch_add(n1 as u64, std::sync::atomic::Ordering::Relaxed);
            let mut o = 0; for r in &k3 { let m = r.1.len() / 4; let _ = r.2.send(v[o..o + m].to_vec()); o += m; }
        }
        else if !k3.is_empty() { let q: Vec<[u64; 4]> = k3.iter().flat_map(|r| r.1.chunks(4).map(|c| [c[0], c[1], c[2], c[3]])).collect();
            let tr = crate::cardtree::tree_down(&ctab, &q); let (itx, irx) = channel();
            if tr.l1.is_empty() { let _ = itx.send(Vec::new()); } else { reqs.push((2, tr.l1.iter().flat_map(|&(a, w)| [a, w]).collect(), itx)); }
            k3w = Some((tr, irx)); }
        for kind in 0..2 {
            // kind 2 (speed agent, 2026-11-20): chance nodes of depth 1 as (node, freeze) pairs, served with the nodes of kind 1 (whose
            // freeze is 0) in one chain; the freeze word is that of ch_insert_cz
            let mine: Vec<&Req> = reqs.iter().filter(|r| if kind == 1 { r.0 >= 1 } else { r.0 == 0 }).collect();
            if mine.is_empty() { continue; }
            let all: Vec<u64> = mine.iter().flat_map(|r| -> Vec<u64> { if r.0 == 2 { r.1.iter().step_by(2).copied().collect() } else { r.1.clone() } }).collect();
            let fzv: Vec<u64> = mine.iter().flat_map(|r| -> Vec<u64> { if r.0 == 2 { r.1.iter().skip(1).step_by(2).copied().collect() } else { vec![0; r.1.len()] } }).collect();
            let anyfz = kind == 1 && fzv.iter().any(|&m| m != 0);
            assert!(!anyfz || (dedup && ord >= 4), "the freeze on the card needs G2048_GPUDEDUP and G2048_GPUORDER 4 (the defaults)");
            let mut v = vec![0f32; all.len()]; lap!(0);
            // a very large request (a deep unpruned search on many games) goes to the card in parts, so the buffers of a part are
            // bounded (2^18 nodes: at most 128 MB of slots and 400 MB of hash table); the leaves are then shared inside a part only
            let mut done = 0usize;
            for (pi, part) in all.chunks(chunk).enumerate() { let n = part.len();
                if n > cap { cu.free(db); cu.free(dv); if dfz != 0 { cu.free(dfz); dfz = 0; } cap = n.next_power_of_two(); db = cu.alloc(cap * 8)?; dv = cu.alloc(cap * 4)?; }
                if anyfz && dfz == 0 { dfz = cu.alloc(cap * 8)?; }
                cu.upload(db, part)?; if anyfz { cu.upload(dfz, &fzv[pi * chunk..pi * chunk + n])?; } lap!(1);
                // G2048_NODEDUMP=PATH (speed agent's insert bench, 2026-11-20): every 40th request of chance nodes, up to 24, appends
                // u64 n, then the n nodes, for src/bin/valorder_bench.rs
                if kind == 1 { if let Ok(path) = std::env::var("G2048_NODEDUMP") { nodedumpn += 1;
                    if nodedumpn % 40 == 0 && nodedumpn / 40 <= 24 { use std::io::Write; let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path)?;
                        f.write_all(&(n as u64).to_le_bytes())?; f.write_all(unsafe { std::slice::from_raw_parts(part.as_ptr() as *const u8, n * 8) })?; } } }
                let ni = n as i32; if prof { GPROF[8].fetch_add(1, std::sync::atomic::Ordering::Relaxed); GPROF[9].fetch_add(n as u64, std::sync::atomic::Ordering::Relaxed); }
                if kind == 1 && dedup {
                    // every leaf that the nodes can have fits: 8 per empty cell (2 tiles, 4 moves), so the table is never full and a probe always ends
                    let cand: usize = part.iter().map(|&a| 8 * crate::board::count_empty(a) as usize).sum(); let size = (cand + 1).next_power_of_two().max(1 << 16);
                    if size > hcap { if hcap > 0 { cu.free(dk); cu.free(dhv); if dlist != 0 { cu.free(dlist); } } hcap = size; dk = cu.alloc(size * 8)?; dhv = cu.alloc(size * 4)?; dlist = if pack { cu.alloc(size * 4)? } else { 0 }; }
                    cu.zero(dk, size * 8)?; lap!(2); if prof { GPROF[10].fetch_add(size as u64, std::sync::atomic::Ordering::Relaxed); }
                    let (mask, su) = ((size - 1) as u32, size as u32);
                    if ord >= 1 && n > mcap { if mcap > 0 { cu.free(dmine); cu.free(drew); cu.free(dlp); } mcap = n.next_power_of_two();
                        dmine = cu.alloc(mcap * 128 * 4)?; drew = cu.alloc(mcap * 128 * 4)?; dlp = cu.alloc(mcap * 128 * 4)?;
                        if sortb > 0 { if dlp2 != 0 { cu.free(dlp2); } dlp2 = cu.alloc(mcap * 128 * 4)?; } }
                    if ord >= 2 {
                        cu.zero(dcount, 8)?;
                        if ord >= 4 { let pn = (n + 1023) / 1024 * 1024; let e = cand / 8; let ne2 = (2 * e) as i32;
                            if pn > ecap || e > ecap * 16 { if ecap > 0 { cu.free(dcnt); cu.free(del); } ecap = pn.next_power_of_two(); dcnt = cu.alloc(ecap * 4)?; del = cu.alloc(ecap * 16 * 4)?; }
                            cu.zero(dcnt, pn * 4)?; let gn = ((n + 127) / 128) as u32;
                            cu.launch(&ks[18], gn, 128, 0, &mut args!(db, ni, dcnt))?;
                            cu.launch(&ks[15], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?; cu.launch(&ks[16], (pn / 1024) as u32, 1024, 0, &mut args!(dcnt, dtot2))?;
                            cu.launch(&ks[19], gn, 128, 0, &mut args!(db, ni, dcnt, del))?;
                            if ne2 > 0 { if anyfz { cu.launch(&ks[21], ((ne2 as usize + 127) / 128) as u32, 128, 0, &mut args!(db, del, ne2, dk, mask, dmine, drew, dlp, dcount, dfz))?; }
                                else { cu.launch(&ks[20], ((ne2 as usize + 127) / 128) as u32, 128, 0, &mut args!(db, del, ne2, dk, mask, dmine, drew, dlp, dcount))?; } } }
                        else if ord >= 3 { cu.launch(&ks[13], ((n * 2 + 127) / 128) as u32, 128, 0, &mut args!(db, ni, dk, mask, dmine, drew, dlp, dcount))?; }
                        else { cu.launch(&ks[10], ((n * 32 + 127) / 128) as u32, 128, 0, &mut args!(db, ni, dk, mask, dmine, drew, dlp, dcount))?; } lap!(3);
                        if prof && !evprof { let mut m = [0u32; 2]; cu.download(dcount, &mut m)?; GPROF[11].fetch_add(m[0] as u64, std::sync::atomic::Ordering::Relaxed); GPROF[12].fetch_add(m[1] as u64, std::sync::atomic::Ordering::Relaxed);
                            // every 32nd request: the distinct leaves against the distinct leaves up to symmetry (the smallest of the 8 images)
                            if GPROF[8].load(std::sync::atomic::Ordering::Relaxed) % 32 == 0 {
                                let mut kk = vec![0u64; size]; cu.download(dk, &mut kk)?;
                                let keys: Vec<u64> = kk.into_iter().filter(|&x| x != 0).collect();
                                let canon: std::collections::HashSet<u64> = keys.iter().map(|&x| crate::net::syms(x).into_iter().min().unwrap()).collect();
                                GPROF[13].fetch_add(keys.len() as u64, std::sync::atomic::Ordering::Relaxed); GPROF[14].fetch_add(canon.len() as u64, std::sync::atomic::Ordering::Relaxed); }
                            tp = Instant::now(); }   // the counting is not part of the value step
                        // G2048_LEAFDUMP=PATH (speed agent's bench, 2026-11-20): every 40th request, up to 24, appends the leaf list as
                        // u64 table size, u64 count, then count (slot u64, key u64) pairs in list order, for src/bin/valorder_bench.rs
                        if let Ok(path) = std::env::var("G2048_LEAFDUMP") { dumpn += 1;
                            if dumpn % 40 == 0 && dumpn / 40 <= 24 {
                                let mut m = [0u32; 2]; cu.download(dcount, &mut m)?; let mu = m[0] as usize;
                                let mut kk = vec![0u64; size]; cu.download(dk, &mut kk)?; let mut ls = vec![0u32; mu.max(1)]; if mu > 0 { cu.download(dlp, &mut ls[..mu])?; }
                                let mut out: Vec<u64> = vec![size as u64, mu as u64]; for &h in &ls[..mu] { out.push(h as u64); out.push(kk[h as usize]); }
                                use std::io::Write; let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path)?;
                                f.write_all(unsafe { std::slice::from_raw_parts(out.as_ptr() as *const u8, out.len() * 8) })?; }
                            tp = Instant::now(); }
                        // one thread per leaf that can exist (cand); those past the count on the card end at once
                        let gc = ((cand + 127) / 128) as u32;
                        if sortb > 0 { let nb = (1usize << sortb).max(1024); let nbl = (nb / 1024) as u32;
                            cu.zero(dhist, nb * 4)?; cu.launch(&ks[14], gc, 128, 0, &mut args!(dk, dlp, dcount, dhist, spec))?;
                            cu.launch(&ks[15], nbl, 1024, 0, &mut args!(dhist, dtot))?; cu.launch(&ks[16], nbl, 1024, 0, &mut args!(dhist, dtot))?;
                            cu.launch(&ks[17], gc, 128, 0, &mut args!(dk, dlp, dcount, dhist, spec, dlp2))?; lap!(15);
                            if ttbits > 0 { cu.launch(&ks[30], gc, 128, 0, &mut args!(dw, dk, dhv, dlp2, dcount, ttk, ttv, tto, ttov, ttmask, ttcnt, ttlim, ttst, ttost, ttreq))?; } else { cu.launch(&ks[11], gc, 128, 0, &mut args!(dw, dk, dhv, dlp2, dcount))?; } }
                        else { if ttbits > 0 { cu.launch(&ks[30], gc, 128, 0, &mut args!(dw, dk, dhv, dlp, dcount, ttk, ttv, tto, ttov, ttmask, ttcnt, ttlim, ttst, ttost, ttreq))?; } else { cu.launch(&ks[11], gc, 128, 0, &mut args!(dw, dk, dhv, dlp, dcount))?; } } lap!(4);
                    } else if order {
                        cu.launch(&ks[7], ((n * 32 + 127) / 128) as u32, 128, 0, &mut args!(db, ni, dk, mask, dmine))?; lap!(3);
                        let total = (n * 128) as u32;
                        cu.launch(&ks[8], ((n * 128 + 127) / 128) as u32, 128, 0, &mut args!(dw, dk, dhv, dmine, total))?; lap!(4);
                    } else {
                        cu.launch(&ks[2], ((n * 32 + 127) / 128) as u32, 128, 0, &mut args!(db, ni, dk, mask))?; lap!(3);
                        if pack { cu.zero(dcount, 8)?; cu.launch(&ks[5], ((size + 127) / 128) as u32, 128, 0, &mut args!(dk, su, dlist, dcount))?;
                            let mut m = [0u32; 2]; cu.download(dcount, &mut m)?; let mu = m[0];
                            if prof { GPROF[11].fetch_add(mu as u64, std::sync::atomic::Ordering::Relaxed); }
                            if mu > 0 { cu.launch(&ks[6], ((mu as usize + 127) / 128) as u32, 128, 0, &mut args!(dw, dk, dhv, dlist, mu))?; } }
                        else { cu.launch(&ks[3], ((size + 127) / 128) as u32, 128, 0, &mut args!(dw, dk, dhv, su))?; } lap!(4);
                    }
                    if ord >= 2 { cu.launch(&ks[12], ((n + 127) / 128) as u32, 128, 0, &mut args!(dw, db, dv, ni, dhv, dmine, drew))?; }
                    else if order { cu.launch(&ks[9], ((n + 127) / 128) as u32, 128, 0, &mut args!(dw, db, dv, ni, dhv, dmine))?; }
                    else { cu.launch(&ks[4], ((n + 127) / 128) as u32, 128, 0, &mut args!(dw, db, dv, ni, dk, dhv, mask))?; } lap!(5);
                } else {
                    cu.launch(&ks[kind], ((n + 127) / 128) as u32, 128, 0, &mut args!(dw, db, dv, ni))?;
                }
                cu.download(dv, &mut v[done..done + n])?; lap!(6); done += n;
            }
            let mut off = 0;
            for r in mine { let m = if r.0 == 2 { r.1.len() / 2 } else { r.1.len() }; let _ = r.2.send(v[off..off + m].to_vec()); off += m; } lap!(7); evflush!();
        }
        if let Some((tr, irx)) = k3w { let v1 = irx.recv().unwrap(); let v = crate::cardtree::tree_up(tr, &v1); let mut off = 0;
            for r in &k3 { let m = r.1.len() / 4; let _ = r.2.send(v[off..off + m].to_vec()); off += m; } }
        if ttbits > 0 { let mut c = [0u32; 24]; let nc = if tthist { 24 } else { 4 }; cu.download(ttcnt, &mut c[..nc])?; use std::sync::atomic::Ordering::Relaxed;
            TTSTAT[0].fetch_add(c[1] as u64, Relaxed); TTSTAT[1].fetch_add(c[2] as u64, Relaxed); TTSTAT[3].fetch_add(c[3] as u64, Relaxed);
            if tthist { for b in 0..16 { TTHIST[b].fetch_add(c[4 + b] as u64, Relaxed); } }
            let ins_req = c[0] as u64 - TTLAST.swap(0, Relaxed); TTSTAT[4].fetch_add(ins_req, Relaxed); TTSTAT[5].fetch_add(1, Relaxed);
            if c[0] >= ttlim { std::mem::swap(&mut ttk, &mut tto); std::mem::swap(&mut ttv, &mut ttov); std::mem::swap(&mut ttst, &mut ttost); cu.zero(ttk, 8usize << ttbits)?; cu.zero(ttcnt, nc * 4)?; TTSTAT[2].fetch_add(1, Relaxed); }
            else { let mut z = [0u32; 24]; z[0] = c[0]; cu.upload(ttcnt, &z[..nc])?; TTLAST.store(c[0] as u64, Relaxed); }
            ttreq = ttreq.wrapping_add(1); }
        SERVE_NS.fetch_add(tserve.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
    }
    Ok(())
}

/// The 3-ply search of a board, as the luck tools need it: for each legal move d its afterstate, its reward, its score
/// (`Search::scores(b, 3)[d]`: reward + value with two chance layers), and for every new tile on the afterstate (in the
/// order of the cells, the 2 before the 4) the state value of the board that tile gives (`Search::state_v(board, 3, 1)`,
/// 0 for a dead board).
pub struct Move3 { pub ok: [bool; 4], pub x: [u64; 4], pub r: [u32; 4], pub sc: [f32; 4], pub fb: [[f32; 32]; 4],
    /// bit k of dead[d]: the board after the k-th new tile on the afterstate of move d has no legal move (its state value is None)
    pub dead: [u32; 4] }
impl Move3 {
    /// the move `Search::choose_v(b, 3)` picks: the first best score in the order left, right, up, down
    pub fn best(&self) -> Option<usize> { let mut b: Option<(f32, usize)> = None; for d in 0..4 { if self.ok[d] && b.map_or(true, |(v, _)| self.sc[d] > v) { b = Some((self.sc[d], d)); } } b.map(|x| x.1) }
    /// the index of the new tile that turns the afterstate of move d into `next` (cells in order, the 2 before the 4)
    fn slot(&self, d: usize, next: u64) -> usize { let x = self.x[d]; let diff = next ^ x; let i = (diff.trailing_zeros() / 4) as u64; let tile = (next >> (4 * i)) & 0xF;
        let below = (0..i).filter(|&c| (x >> (4 * c)) & 0xF == 0).count(); 2 * below + tile as usize - 1 }
    /// the state value of `next` = afterstate of move d plus one new tile
    pub fn state_v(&self, d: usize, next: u64) -> f32 { self.fb[d][self.slot(d, next)] }
    /// the move d whose afterstate plus one new tile (a 2 or a 4 on an empty cell) is `s`, if any
    fn parent_of(&self, s: u64) -> Option<usize> { (0..4).find(|&d| { if !self.ok[d] { return false; } let x = self.x[d]; let diff = s ^ x; if diff == 0 || s & x != x { return false; }
        let i = diff.trailing_zeros() / 4; (x >> (4 * i)) & 0xF == 0 && diff >> (4 * i) <= 2 }) }
}
/// `Move3` of every board of the list with one request to the GPU. The last chance layer (every afterstate two moves
/// down, without repeats) is computed by the GPU; the two layers above it are computed here with the operations of
/// Search::fbest and Search::fchance in their order (f32 reward + value, strictly greater in the order of the moves,
/// f64 sum of 0.9 or 0.1 times the best, divided by the number of empty cells, cast to f32). Checked bit for bit
/// against Search::scores by src/bin/gpucheck.rs. Not valid with G2048_LEAFMIN or a pruned search (cprob > 0).
pub fn batch3(t: &crate::board::Tables, gpu: &GpuNodes, boards: &[u64]) -> Vec<Move3> { batch3_with(t, boards, |nodes| gpu.eval(1, nodes)) }
/// `batch3` with the values of the chance nodes of depth 1 given by `eval` (one call, the nodes without repeats)
pub fn batch3_with(t: &crate::board::Tables, boards: &[u64], eval: impl FnOnce(Vec<u64>) -> Vec<f32>) -> Vec<Move3> {
    use crate::board::count_empty;
    let mut index: std::collections::HashMap<u64, u32> = std::collections::HashMap::with_capacity(boards.len() * 64);
    let mut list: Vec<u64> = Vec::new();
    // per board: for each legal move and each new tile, the replies as (node, reward)
    let mut item: Vec<(u32, u32, u8)> = Vec::new(); let mut start: Vec<usize> = Vec::with_capacity(boards.len() + 1);
    let mut out: Vec<Move3> = Vec::with_capacity(boards.len());
    for &s0 in boards { start.push(item.len());
        let mut m = Move3 { ok: [false; 4], x: [0; 4], r: [0; 4], sc: [0.0; 4], fb: [[0.0; 32]; 4], dead: [0; 4] };
        for d in 0..4 { let (x, r) = t.mv(s0, d); if x == s0 { continue; } m.ok[d] = true; m.x[d] = x; m.r[d] = r;
            let sp = t.spawned(x);
            for i in 0..16 { if (x >> (4 * i)) & 0xF != 0 { continue; } for tile in [1u64, 2] { let s = x | tile << (4 * i); let (x4, r4) = t.mv4(&sp, i, tile);
                let k = (0..4).filter(|&q| x4[q] != s).count() as u8; if k == 0 { item.push((u32::MAX, 0, 0)); }
                for q in 0..4 { if x4[q] != s { let n = *index.entry(x4[q]).or_insert_with(|| { list.push(x4[q]); list.len() as u32 - 1 }); item.push((n, r4[q], k)); } } } } }
        out.push(m); }
    let vals = if list.is_empty() { Vec::new() } else { eval(list) };
    for (g, m) in out.iter_mut().enumerate() { let mut j = start[g];
        for d in 0..4 { if !m.ok[d] { continue; } let ne = count_empty(m.x[d]) as usize; let mut sum = 0f64;
            for k in 0..2 * ne { let it = item[j]; let mut best: Option<f32> = None;
                let mut ms = 0.0f64;
                if it.2 == 0 { j += 1; } else { for _ in 0..it.2 { let (n, r, _) = item[j]; let v = r as f32 + vals[n as usize]; ms += v as f64; if best.map_or(true, |bv| v > bv) { best = Some(v); } j += 1; } }
                let fb = best.unwrap_or(0.0); m.fb[d][k] = fb; if best.is_none() { m.dead[d] |= 1 << k; }   // fb feeds the luck block: the plain best
                let lm = crate::search::maxlam(); let fs = if lm != 0.0 && best.is_some() { crate::search::lam_mix(fb, ms / it.2 as f64, crate::search::lamn(if crate::search::maxlamlo() != 0 && crate::net::tile_sum(m.x[d]) + 2 + 2 * ((k & 1) as u64) < crate::search::maxlamlo() { 0 } else { it.2 as u32 })) } else { fb };
                sum += (if k & 1 == 0 { 0.9f64 } else { 0.1f64 }) * fs as f64; }
            m.sc[d] = m.r[d] as f32 + (sum / ne as f64) as f32; } }
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// Games in flight: the search of luck with its last chance layer on the GPU, without a change of luck's game loop.
//
// Each game runs on its own thread (the rayon pool is made large: `--gpuflight K` games at once). `GS` wraps the
// `Search` of a game and answers the calls luck makes (scores, choose_v, choose, state_v, state_vp, after_v) with the
// same f32 as `Search`: it first walks the tree of the call down to the chance nodes of depth 1, asks the `Flight` for
// the ones it does not hold yet and sleeps; the `Flight` sends the requests of all sleeping games to the GPU in one
// batch; then `GS` computes the upper layers on the CPU with the operations of Search::fbest and Search::fchance in
// their order. Every other use of the search goes to the wrapped `Search` (GS derefs to it).
// ---------------------------------------------------------------------------------------------------------------------
use crate::board::{count_empty, Tables};
use crate::search::Search;
use std::cell::RefCell;
use std::sync::Condvar;
use std::time::{Duration, Instant};

#[derive(Default, Clone, Copy)]
pub struct Mul64;
impl std::hash::BuildHasher for Mul64 { type Hasher = MulH; fn build_hasher(&self) -> MulH { MulH(0) } }
pub struct MulH(u64);
impl std::hash::Hasher for MulH {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, b: &[u8]) { for &x in b { self.0 = (self.0 ^ x as u64).wrapping_mul(0x100000001B3); } }
    fn write_u64(&mut self, x: u64) { self.0 = ((self.0 ^ x).wrapping_mul(0x9E3779B97F4A7C15)).rotate_left(29); }
    fn write_u32(&mut self, x: u32) { self.write_u64(x as u64); }
}

struct FState { active: usize, queue: Vec<(Vec<u64>, Sender<Vec<f32>>)>, first: Option<Instant>, stop: bool }
/// the batcher of the games in flight: one GPU request for all the games that wait
/// the cycle counter: the flight's own timing reads it instead of the clock (a clock read is a system call under hpet);
/// `report` converts it with the ratio of clock to counter over the whole run
#[inline(always)] fn tsc() -> u64 { unsafe { core::arch::x86_64::_rdtsc() } }
pub struct Flight { gpu: GpuNodes, st: Mutex<FState>, cv: Condvar, pub batches: std::sync::atomic::AtomicU64, pub nodes: std::sync::atomic::AtomicU64, frac: f64, wait: Duration, t0: Instant, tsc0: u64, gpu_ns: std::sync::atomic::AtomicU64 }
/// A batch leaves when the share FLIGHT_FRAC of the live games waits, or when the first waiting game has waited
/// FLIGHT_WAIT_US microseconds. With the share at 1 the games and the GPU take turns (every game waits while the GPU
/// works); at one half, half of the games compute while the GPU serves the other half. G2048_FLIGHT_FRAC and
/// G2048_FLIGHT_WAIT_US override the defaults (for tuning).
const FLIGHT_FRAC: f64 = 0.5;
const FLIGHT_WAIT_US: u64 = 1500;

/// `--gpuflight K` on the command line: make the rayon pool K threads large (K games in flight). Call it first in main.
pub fn flight_pool() {
    let a: Vec<String> = std::env::args().collect();
    if let Some(i) = a.iter().position(|x| x == "--gpuflight") { let k: usize = a[i + 1].parse().expect("--gpuflight K");
        CORES.store(std::thread::available_parallelism().map_or(1, |n| n.get()), std::sync::atomic::Ordering::Relaxed);
        rayon::ThreadPoolBuilder::new().num_threads(k).stack_size(4 << 20).build_global().expect("--gpuflight: the rayon pool exists already"); }
}
static CORES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// the CPUs this process may run on when the games are in flight (the pool is larger than that), else the pool size
pub fn cores() -> usize { let c = CORES.load(std::sync::atomic::Ordering::Relaxed); if c > 0 { c } else { rayon::current_num_threads() } }

/// the G2048_LEAF* settings the card kernels implement (or that do not change a value); --gpuflight refuses any other G2048_LEAF*.
/// Whoever puts a leaf setting into kernels/fastleaf.cu adds its names here.
pub const CARD_LEAF_OK: &[&str] = &["G2048_LEAFCACHE", "G2048_LEAFDUMP", "G2048_LEAFFAR", "G2048_LEAFTT", "G2048_LEAFTTHIST"];   // LEAFTT: a cache, values unchanged
impl Flight {
    /// with `--gpuflight K` on the command line: the weights of `net` go to the GPU and the batcher starts. Else None.
    pub fn from_args(net: &Net, net_name: &str) -> Option<&'static Flight> { Self::from_args_folded(net, net_name, 63) }
    /// `from_args` for a network relabelled in memory with shift `sh` (see GpuNodes::start_folded)
    pub fn from_args_folded(net: &Net, net_name: &str, sh: u32) -> Option<&'static Flight> {
        if !std::env::args().any(|x| x == "--gpuflight") { return None; }
        assert!(std::env::var("G2048_LEAFMIN").is_err(), "--gpuflight does not know G2048_LEAFMIN");
        // data agent 2026-11-22: a leaf setting of search.rs that the card does not implement would leave the card leaves raw
        // and the arm would play as base. Refuse every G2048_LEAF* setting outside the list of what the card does.
        for (k, _) in std::env::vars() { if k.starts_with("G2048_LEAF") && !CARD_LEAF_OK.contains(&k.as_str()) {
            panic!("--gpuflight does not implement {k}: its card leaves would play without it. Run on the CPU (PLAYER_FLIGHT=0) or implement it in kernels/fastleaf.cu and add it to CARD_LEAF_OK"); } }
        // A GPU without room (another job holds it, or has started and not yet taken its memory) is not an error of the
        // run: wait and try again, every 20 s for up to G2048_GPUWAIT seconds (default 3600; 0 = fail at once). 2026-11-19.
        let wait: u64 = std::env::var("G2048_GPUWAIT").ok().and_then(|v| v.parse().ok()).unwrap_or(3600); let t0 = Instant::now(); let mut tries = 0u32;
        let gpu = loop { match GpuNodes::start_folded(net, net_name, sh) { Ok(g) => break g,
            Err(e) => { tries += 1; if t0.elapsed().as_secs() >= wait { panic!("--gpuflight: no GPU after {} tries in {} s: {e}", tries, t0.elapsed().as_secs()); }
                eprintln!("--gpuflight: the GPU has no room yet ({e}); try {tries}, the next one in 20 s (G2048_GPUWAIT = {wait} s in all)"); std::thread::sleep(Duration::from_secs(20)); } } };
        let envf = |k: &str, d: f64| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(d);
        let f: &'static Flight = Box::leak(Box::new(Flight { gpu, st: Mutex::new(FState { active: 0, queue: Vec::new(), first: None, stop: false }), cv: Condvar::new(), batches: Default::default(), nodes: Default::default(),
            frac: envf("G2048_FLIGHT_FRAC", FLIGHT_FRAC), wait: Duration::from_micros(envf("G2048_FLIGHT_WAIT_US", FLIGHT_WAIT_US as f64) as u64), t0: Instant::now(), tsc0: tsc(), gpu_ns: Default::default() }));
        std::thread::spawn(move || f.run()); tmem_start();
        Some(f)
    }
    fn run(&self) {
        loop {
            let mut st = self.st.lock().unwrap();
            while st.queue.is_empty() && !st.stop { st = self.cv.wait(st).unwrap(); }
            if st.stop { return; }
            // wait until every live game waits, or until the first one has waited long enough
            loop { if st.queue.len() as f64 >= (st.active as f64 * self.frac).max(1.0) { break; }
                let left = self.wait.checked_sub(st.first.unwrap().elapsed()); let Some(left) = left else { break };
                st = self.cv.wait_timeout(st, left).unwrap().0; }
            let batch = std::mem::take(&mut st.queue); st.first = None; drop(st);
            let all: Vec<u64> = batch.iter().flat_map(|r| r.0.iter().copied()).collect();
            let (wk, ws) = wire();
            self.batches.fetch_add(1, std::sync::atomic::Ordering::Relaxed); self.nodes.fetch_add((all.len() / ws) as u64, std::sync::atomic::Ordering::Relaxed);
            let tg = tsc(); let v = self.gpu.eval(wk, all); self.gpu_ns.fetch_add(tsc().saturating_sub(tg), std::sync::atomic::Ordering::Relaxed); let mut off = 0;
            for r in batch { let m = r.0.len() / ws; let _ = r.1.send(v[off..off + m].to_vec()); off += m; }
        }
    }
    fn request(&self, nodes: Vec<u64>, chan: &(Sender<Vec<f32>>, Receiver<Vec<f32>>)) -> Vec<f32> {
        // a game that runs as a coroutine (par_games) hands its nodes to its worker and lets the other games run
        let nodes = match co_request(nodes) { Ok(v) => return v, Err(n) => n };
        // the batcher is woken by the first request of a batch (it starts its clock) and by the one that completes the
        // share, not by every request (256 wake-ups per batch cost more system time than the search itself)
        let wake = { let mut st = self.st.lock().unwrap(); if st.first.is_none() { st.first = Some(Instant::now()); } st.queue.push((nodes, chan.0.clone()));
            st.queue.len() == 1 || st.queue.len() as f64 >= (st.active as f64 * self.frac).max(1.0) };
        if wake { self.cv.notify_one(); }
        chan.1.recv().unwrap()
    }
    fn enter(&self) { self.st.lock().unwrap().active += 1; }
    fn leave(&self) { self.st.lock().unwrap().active -= 1; self.cv.notify_all(); }
    /// one line for the log: how the batches went
    pub fn report(&self) -> String { crate::repr_gpushare::server_alive(); let (b, n) = (self.batches.load(std::sync::atomic::Ordering::Relaxed), self.nodes.load(std::sync::atomic::Ordering::Relaxed));
        format!("{} requests to the GPU, {:.0} chance nodes per request, {:.1} s since the GPU was ready, the server busy {:.1} s of them; {}", b, n as f64 / b.max(1) as f64, self.t0.elapsed().as_secs_f64(), SERVE_NS.load(std::sync::atomic::Ordering::Relaxed) as f64 / 1e9, tcap_report()) + &tt_report() + &{ let c: Vec<f64> = CTSTAT.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed) as f64).collect();
                if c[0] > 0.0 { format!(" | card walk: {:.0} requests, {:.1} roots, {:.1} nodes of depth 2 and more and {:.1} of depth 1 per request", c[0], c[1] / c[0], c[2] / c[0], c[3] / c[0]) } else { String::new() } }
            + &(if GPROF[8].load(std::sync::atomic::Ordering::Relaxed) > 0 { let g: Vec<f64> = GPROF.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed) as f64).collect();
                format!(" | steps in s: collect {:.1}, upload {:.1}, zero {:.1}, insert {:.1}, sort {:.1}, value {:.1}, combine {:.1}, download {:.1}, send {:.1} | {:.0} server requests, {:.0} nodes, {:.0} hash slots and {:.0} distinct leaves per request ({:.0} leaf references; up to symmetry, sampled: {:.4} of the distinct leaves remain)",
                    g[0] / 1e9, g[1] / 1e9, g[2] / 1e9, g[3] / 1e9, g[15] / 1e9, g[4] / 1e9, g[5] / 1e9, g[6] / 1e9, g[7] / 1e9, g[8], g[9] / g[8], g[10] / g[8], g[11] / g[8], g[12] / g[8], g[14] / g[13].max(1.0)) } else { String::new() }) }
}

/// The search of one game in flight. `GS::new(search, flight)`: with `flight` None, or a squeeze table, every call goes
/// to `search` unchanged. A pruned search (0 < cprob <= 1) runs here since 2026-11-18 with the keys of `Search::pkey`
/// (runs/speed_apply_cprobkey.py): a value is a function of (board, depth, class of the path probability), so it is the
/// same number as on the CPU with that rule. G2048_GPUCPROB=0 sends pruned searches back to the CPU.
// The tables of one game in flight (2026-11-19, in place of three hash tables of std: they were 20% of the feeding time).
// Open addressing with linear probes; emptied in one step by a new generation; doubled when half full. A key found is
// the key stored, so every value read is the value written: the tables change the time, never a number.
/// bytes held by the T1 and T2 tables of all games (architecture agent, 2026-11-21): now, peak, and samples at each request
pub static PIPEAUTO_WIDE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static PIPEAUTO_CYC: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static TCAP: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
pub static TCAP_PEAK: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
pub static TCAP_SUM: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
pub static TCAP_N: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
fn tcap_add(d: i64) { let n = TCAP.fetch_add(d, std::sync::atomic::Ordering::Relaxed) + d; TCAP_PEAK.fetch_max(n, std::sync::atomic::Ordering::Relaxed); }
/// G2048_TSHRINK=1: at a new root, a table more than 4 times larger than its content of the last root is made again at
/// twice that content (at least its first size). The values do not depend on the size of a table, so the bytes stay the same.
fn tshrink() -> bool { static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *V.get_or_init(|| std::env::var("G2048_TSHRINK").map_or(false, |v| v == "1")) || TIGHT.load(std::sync::atomic::Ordering::Relaxed) }
/// G2048_TMEM=GB (2026-11-21 23:30): TSHRINK only while MemAvailable is under GB (a thread reads /proc/meminfo every 2 s)
pub static TIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static TIGHT_S: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub fn tmem_start() { let Some(gb) = std::env::var("G2048_TMEM").ok().and_then(|v| v.parse::<f64>().ok()) else { return };
    std::thread::spawn(move || loop { let kb = std::fs::read_to_string("/proc/meminfo").ok().and_then(|m| m.lines().find(|l| l.starts_with("MemAvailable:")).and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok()));
        let t = kb.is_some_and(|k| k < gb * 1048576.0); TIGHT.store(t, std::sync::atomic::Ordering::Relaxed); if t { TIGHT_S.fetch_add(2, std::sync::atomic::Ordering::Relaxed); }
        std::thread::sleep(Duration::from_secs(2)); }); }
pub fn tcap_report() -> String { use std::sync::atomic::Ordering::Relaxed; let n = TCAP_N.load(Relaxed).max(1);
    format!("game tables (T1, T2): {:.1} MB on average at the requests, {:.1} MB at the peak; G2048_PIPEAUTO: {} of {} cycles with four groups; G2048_TMEM: {} s tight", TCAP_SUM.load(Relaxed) as f64 / n as f64 / 1e6, TCAP_PEAK.load(Relaxed) as f64 / 1e6, PIPEAUTO_WIDE.load(Relaxed), PIPEAUTO_CYC.load(Relaxed), TIGHT_S.load(Relaxed)) }
#[derive(Clone, Copy)] struct E1 { k: u64, g: u32, v: f32 }
/// chance nodes of depth 1: afterstate -> value from the GPU (NaN while its request is on the way)
struct T1 { e: Vec<E1>, gen: u32, len: usize, moved: bool }
impl T1 {
    fn new(bits: u32) -> T1 { tcap_add(16 << bits); T1 { e: vec![E1 { k: 0, g: 0, v: 0.0 }; 1 << bits], gen: 1, len: 0, moved: false } }
    fn fit(&mut self, bits: u32, need: usize) { let n = (2 * need).next_power_of_two().max(1 << bits); if self.e.len() > 4 * n { tcap_add(16 * (n as i64 - self.e.len() as i64)); self.e = vec![E1 { k: 0, g: 0, v: 0.0 }; n]; self.gen = 1; self.len = 0; } }
    #[inline(always)] fn slot(&self, k: u64) -> usize { (k.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as usize & (self.e.len() - 1) }
    #[inline(always)] fn find(&self, k: u64) -> Option<usize> { let m = self.e.len() - 1; let mut i = self.slot(k);
        loop { let x = unsafe { self.e.get_unchecked(i) }; if x.g != self.gen { return None; } if x.k == k { return Some(i); } i = (i + 1) & m; } }
    /// the slot of k, written with v when k is new: (slot, k was new)
    #[inline(always)] fn put(&mut self, k: u64, v: f32) -> (usize, bool) { if 2 * (self.len + 1) > self.e.len() { self.grow(); }
        let m = self.e.len() - 1; let mut i = self.slot(k); let g = self.gen;
        loop { let x = unsafe { self.e.get_unchecked_mut(i) }; if x.g != g { *x = E1 { k, g, v }; self.len += 1; return (i, true); } if x.k == k { return (i, false); } i = (i + 1) & m; } }
    #[cold] fn grow(&mut self) { let n = self.e.len() * 2; tcap_add(16 * (n / 2) as i64); let old = std::mem::replace(&mut self.e, vec![E1 { k: 0, g: 0, v: 0.0 }; n]); let g = self.gen; self.len = 0; self.moved = true;
        for x in old { if x.g == g { self.put(x.k, x.v); } } }
    fn clear(&mut self) { self.gen = self.gen.wrapping_add(1); if self.gen == 0 { for x in self.e.iter_mut() { x.g = 0; } self.gen = 1; } self.len = 0; }
}
#[derive(Clone, Copy)] struct E2 { k: u64, kd: u32, g: u32, seen: u32, has: u32, v: f32 }
/// chance nodes of depth 2 and more: (afterstate, key of Search::pkey) -> value once computed; `seen`: the call of `ensure` that
/// walked the node last
struct T2 { e: Vec<E2>, gen: u32, len: usize }
impl T2 {
    const EMPTY: E2 = E2 { k: 0, kd: 0, g: 0, seen: 0, has: 0, v: 0.0 };
    fn new(bits: u32) -> T2 { tcap_add(32 << bits); T2 { e: vec![Self::EMPTY; 1 << bits], gen: 1, len: 0 } }
    fn fit(&mut self, bits: u32, need: usize) { let n = (2 * need).next_power_of_two().max(1 << bits); if self.e.len() > 4 * n { tcap_add(32 * (n as i64 - self.e.len() as i64)); self.e = vec![Self::EMPTY; n]; self.gen = 1; self.len = 0; } }
    #[inline(always)] fn slot(&self, k: u64, kd: u32) -> usize { ((k ^ (kd as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93)).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as usize & (self.e.len() - 1) }
    #[inline(always)] fn find(&self, k: u64, kd: u32) -> Option<usize> { let m = self.e.len() - 1; let mut i = self.slot(k, kd);
        loop { let x = unsafe { self.e.get_unchecked(i) }; if x.g != self.gen { return None; } if x.k == k && x.kd == kd { return Some(i); } i = (i + 1) & m; } }
    /// the slot of (k, kd), made (not seen, no value) when it is new
    #[inline(always)] fn put(&mut self, k: u64, kd: u32) -> usize { if 2 * (self.len + 1) > self.e.len() { self.grow(); }
        let m = self.e.len() - 1; let mut i = self.slot(k, kd); let g = self.gen;
        loop { let x = unsafe { self.e.get_unchecked_mut(i) }; if x.g != g { *x = E2 { k, kd, g, seen: 0, has: 0, v: 0.0 }; self.len += 1; return i; } if x.k == k && x.kd == kd { return i; } i = (i + 1) & m; } }
    #[cold] fn grow(&mut self) { let n = self.e.len() * 2; tcap_add(32 * (n / 2) as i64); let old = std::mem::replace(&mut self.e, vec![Self::EMPTY; n]); let g = self.gen; self.len = 0;
        for x in old { if x.g == g { let i = self.put(x.k, x.kd); self.e[i] = x; } } }
    fn clear(&mut self) { self.gen = self.gen.wrapping_add(1); if self.gen == 0 { for x in self.e.iter_mut() { x.g = 0; } self.gen = 1; } self.len = 0; }
}
impl Drop for T1 { fn drop(&mut self) { tcap_add(-16 * self.e.len() as i64); } }
impl Drop for T2 { fn drop(&mut self) { tcap_add(-32 * self.e.len() as i64); } }
struct Tb { t1: T1, t2: T2, stack: Vec<(u64, u32, f32)>, pslot: Vec<u32>, epoch: u32, plast: usize,
    /// the freeze of technique T1 (search::FREEZE: nibble mask of the frozen cells, reward floor) the tables were filled under
    fz: (u64, u32) }
pub struct GS<'a> { s: Search<'a>, fl: Option<&'a Flight>, tb: RefCell<Tb>, chan: (Sender<Vec<f32>>, Receiver<Vec<f32>>),
    /// the 3-ply search of the last board asked (board, record): scores, choose_v and the state values of luck read it
    m3: RefCell<Option<(u64, Move3)>> }
impl<'a> std::ops::Deref for GS<'a> { type Target = Search<'a>; fn deref(&self) -> &Search<'a> { &self.s } }
impl<'a> Drop for GS<'a> { fn drop(&mut self) { if let Some(f) = self.fl { f.leave(); } } }
impl<'a> GS<'a> {
    pub fn new(s: Search<'a>, fl: Option<&'a Flight>) -> Self {
        let pruned_ok = s.cprob > 0.0 && s.cprob <= 1.0 && std::env::var("G2048_GPUCPROB").map_or(true, |v| v != "0");
        let fl = if (s.cprob == 0.0 || pruned_ok) && s.sq.is_none() { fl } else { None };
        if let Some(f) = fl { f.enter(); }
        let bits = if fl.is_some() { (13, 10) } else { (1, 1) };   // without a flight the tables are never used
        GS { s, fl, tb: RefCell::new(Tb { t1: T1::new(bits.0), t2: T2::new(bits.1), stack: Vec::with_capacity(256), pslot: Vec::new(), epoch: 0, plast: 0, fz: (0, 0) }), chan: channel(), m3: RefCell::new(None) }
    }
    #[inline(always)] fn t(&self) -> &Tables { self.s.t }
    /// the freeze of technique T1 (2026-11-20): a value is a function of (board, key, freeze), so the tables of the game are
    /// emptied when the freeze that luck set for the board to move differs from the one they were filled under (Search::with_ctx
    /// empties its chance table the same way). Called at the start of every public call.
    fn sync_fz(&self, tb: &mut Tb) { let f = crate::search::FREEZE.with(|x| x.get());
        if f != tb.fz { assert!((0..16).all(|i| { let n = (f.0 >> (4 * i)) & 15; n == 0 || n == 15 }), "GS: the freeze mask is not made of whole cells");
            tb.t1.clear(); tb.t2.clear(); *self.m3.borrow_mut() = None; tb.fz = f; } }
    /// the freeze word of ch_insert_cz: the frozen cells in bits 0 to 15, the reward floor in bits 32 to 63 (0: no freeze)
    #[inline(always)] fn fz_word(fz: (u64, u32)) -> u64 { if fz.0 == 0 { return 0; } (0..16).fold(0u64, |w, i| w | (((fz.0 >> (4 * i)) & 1) << i)) | (fz.1 as u64) << 32 }
    /// Search::fz_ok: the moves of s the freeze keeps (bit d), every legal move when it keeps none
    #[inline(always)] fn fz_ok(fz: (u64, u32), s: u64, x4: &[u64; 4], r4: &[u32; 4]) -> u8 {
        let (mut ok, mut legal) = (0u8, 0u8);
        for d in 0..4 { if x4[d] == s { continue; } legal |= 1 << d; if fz.0 == 0 || (x4[d] ^ s) & fz.0 == 0 || r4[d] >= fz.1 { ok |= 1 << d; } }
        if ok == 0 { legal } else { ok } }
    /// the depth of a chance node after its own cut (Search::fchance: a branch of probability under cprob is searched one ply)
    #[inline(always)] fn cut(&self, depth: u32, prob: f32) -> u32 { if depth > 1 && self.s.cprob > 0.0 && prob < self.s.cprob { 1 } else { depth } }
    /// the same function as Search::pkey (runs/speed_apply_cprobkey.py): the key of a chance node of depth `depth` (after
    /// its own cut). Without pruning the depth; depth 3: which of its children are cut; depth 4 to 7: the path probability;
    /// u32::MAX: not kept.
    #[inline(always)] fn pkey(&self, a: u64, depth: u32, prob: f32) -> u32 {
        if depth < 3 || !(self.s.cprob > 0.0) { return depth; }
        if depth == 3 { let ne = count_empty(a) as f32;
            return 3 | ((prob * 0.9f64 as f32 / ne < self.s.cprob) as u32) << 8 | ((prob * 0.1f64 as f32 / ne < self.s.cprob) as u32) << 9; }
        if depth >= 8 || !(prob <= 1.0) { return u32::MAX; }
        prob.to_bits() | (depth - 4) << 30
    }
    /// make sure the values of the chance nodes of depth 1 under the given chance nodes (afterstate, depth >= 1) are held
    /// ensure under G2048_CARDTREE=1: the roots not held go to the flight as quads, the answer is their values, which go into T1
    /// (depth 1 after the cut) or T2, where fchance finds them
    fn ensure_card(&self, tb: &mut Tb, roots: &[(u64, u32, f32)]) {
        let fl = self.fl.unwrap();
        if tb.t1.len > 100_000 { tb.t1.clear(); tb.t2.clear(); }
        let fw = Self::fz_word(tb.fz); let (mut q, mut keys): (Vec<u64>, Vec<(u64, u32, u32)>) = (Vec::new(), Vec::new());
        // G2048_CARDEXP (default on, 2026-11-23 23:50): a root of depth 2 or more goes out as its children (the nodes fchance asks below
        // it, freeze applied as fbest does), and its own value is made here from theirs. The children then sit in T1 and T2, as the CPU
        // walk leaves them, so the later searches of the game (the luck column's roots are interior nodes of the main search) find them.
        let exp = cardexp(); let mut parents: Vec<(u64, u32, f32)> = Vec::new(); let mut seen: std::collections::HashSet<(u64, u32)> = std::collections::HashSet::new();
        macro_rules! want { ($a:expr, $depth:expr, $prob:expr) => {{ let (a, depth, prob): (u64, u32, f32) = ($a, $depth, $prob); let d = self.cut(depth, prob);
            let key = if d == 1 { if tb.t1.find(a).is_some() { None } else { Some((a, 1u32, 0u32)) } }
                else { let kd = self.pkey(a, d, prob); assert!(kd != u32::MAX, "G2048_CARDTREE: a root of depth 8 or more has no key");
                    if let Some(i) = tb.t2.find(a, kd) { if tb.t2.e[i].has != 0 { None } else { Some((a, d, kd)) } } else { Some((a, d, kd)) } };
            if let Some(k) = key { if seen.insert((k.0, if k.1 == 1 { 0 } else { k.2 })) { keys.push(k); q.extend_from_slice(&crate::cardtree::quad(a, depth, prob, fw, self.s.cprob)); } } }} }
        for &(a, depth, prob) in roots { let d = self.cut(depth, prob);
            if !exp || d < 2 { want!(a, depth, prob); continue; }
            let kd = self.pkey(a, d, prob); if let Some(i) = tb.t2.find(a, kd) { if tb.t2.e[i].has != 0 { continue; } }
            parents.push((a, depth, prob)); let ne = count_empty(a);
            for i in 0..16 { if (a >> (4 * i)) & 0xF != 0 { continue; }
                for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] { let s = a | (tile << (4 * i)); let pq = prob * p as f32 / ne as f32;
                    let ok = if tb.fz.0 == 0 { 15 } else { let mut x4 = [0u64; 4]; let mut r4 = [0u32; 4]; for dd in 0..4 { (x4[dd], r4[dd]) = self.t().mv(s, dd); } Self::fz_ok(tb.fz, s, &x4, &r4) };
                    for dd in 0..4 { if ok >> dd & 1 == 0 { continue; } let (x, _) = self.t().mv(s, dd); if x == s { continue; } want!(x, d - 1, pq); } } } }
        if !keys.is_empty() {
            tb.plast = keys.len(); let vals = fl.request(q, &self.chan);
            for (&(a, d, kd), v) in keys.iter().zip(vals) { if d == 1 { tb.t1.put(a, v); } else { let i = tb.t2.put(a, kd); let e = &mut tb.t2.e[i]; e.has = 1; e.v = v; } } }
        for &(a, depth, prob) in &parents { let _ = self.fchance(tb, a, depth, prob); }
    }
    fn ensure(&self, tb: &mut Tb, roots: &[(u64, u32, f32)]) {
        if crate::cardtree::cardtree() { return self.ensure_card(tb, roots); }
        let fl = self.fl.unwrap();
        // a long run of moves chosen by tables never passes new_root: keep the tables bounded here too (every public call
        // asks for what it needs through this function before it reads, so a clear at its start loses nothing)
        if tb.t1.len > 100_000 { tb.t1.clear(); tb.t2.clear(); }
        // the usual case after the search of the board: every node asked is already held
        if roots.iter().all(|&(a, depth, prob)| { let d = self.cut(depth, prob); if d == 1 { tb.t1.find(a).is_some() } else { let k = self.pkey(a, d, prob); k != u32::MAX && tb.t2.find(a, k).map_or(false, |i| tb.t2.e[i].has != 0) } }) { return; }
        tb.epoch = tb.epoch.wrapping_add(1); if tb.epoch == 0 { for x in tb.t2.e.iter_mut() { x.seen = 0; } tb.epoch = 1; }
        let ep = tb.epoch; let mut pending: Vec<u64> = Vec::with_capacity(2 * (tb.plast + tb.plast / 4 + 16)); tb.pslot.clear(); tb.t1.moved = false;
        let (fz, fw) = (tb.fz, Self::fz_word(tb.fz));
        { let t = self.t(); tb.stack.clear(); tb.stack.extend_from_slice(roots);
          while let Some((a, depth, prob)) = tb.stack.pop() {
              let depth = self.cut(depth, prob);
              // a node of depth 1 is asked once: it is new to the table (then it goes into the request) or it is held, or asked already in this call
              if depth == 1 { let (i, new) = tb.t1.put(a, f32::NAN); if new { pending.push(a); pending.push(fw); tb.pslot.push(i as u32); } continue; }
              let kd = self.pkey(a, depth, prob);
              if kd != u32::MAX { let i = tb.t2.put(a, kd); let e = unsafe { tb.t2.e.get_unchecked_mut(i) }; if e.seen == ep { continue; } e.seen = ep; if e.has != 0 { continue; } }
              let sp = t.spawned(a); let ne = count_empty(a);
              for i in 0..16 { if (a >> (4 * i)) & 0xF != 0 { continue; } for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] { let s = a | tile << (4 * i); let (x4, r4) = t.mv4(&sp, i, tile);
                  let pq = prob * p as f32 / ne as f32; let ok = Self::fz_ok(fz, s, &x4, &r4);
                  for q in 0..4 { if ok >> q & 1 != 0 { tb.stack.push((x4[q], depth - 1, pq)); } } } } } }
        if pending.is_empty() { return; }
        tb.plast = pending.len() / 2;
        // the table grew while the nodes were collected: their slots are looked up again
        if tb.t1.moved { for (j, &a) in pending.iter().step_by(2).enumerate() { tb.pslot[j] = tb.t1.find(a).unwrap() as u32; } }
        let vals = fl.request(pending, &self.chan);
        for (&i, v) in tb.pslot.iter().zip(vals) { unsafe { tb.t1.e.get_unchecked_mut(i as usize).v = v; } }
    }
    /// Search::fchance for depth >= 1 (the nodes must be held: `ensure` first)
    fn fchance(&self, tb: &mut Tb, a: u64, depth: u32, prob: f32) -> f32 {
        let depth = self.cut(depth, prob);
        if depth == 1 { return tb.t1.e[tb.t1.find(a).expect("GS: a chance node was not asked for")].v; }
        let kd = self.pkey(a, depth, prob);
        if kd != u32::MAX { if let Some(i) = tb.t2.find(a, kd) { let e = &tb.t2.e[i]; if e.has != 0 { return e.v; } } }
        let ne = count_empty(a);
        let v = if ne == 0 { self.s.net.v(a) } else { let mut sum = 0.0f64;
            for i in 0..16 { if (a >> (4 * i)) & 0xF != 0 { continue; }
                for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] { let s = a | (tile << (4 * i));
                    let b = self.fbest(tb, s, depth - 1, prob * p as f32 / ne as f32);
                    let lm = crate::search::maxlam(); let b = if lm != 0.0 { b.map(|(v, d)| { let (mm, mn) = crate::search::LASTMEAN.with(|m| m.get()); (crate::search::lam_mix(v, mm, crate::search::lamn(mn)), d) }) } else { b };
                    sum += p * b.map_or(0.0, |(v, _)| v) as f64; } }
            (sum / ne as f64) as f32 };
        if kd != u32::MAX { let i = tb.t2.put(a, kd); let e = &mut tb.t2.e[i]; e.has = 1; e.v = v; } v
    }
    /// Search::fbest for depth >= 1
    fn fbest(&self, tb: &mut Tb, s: u64, depth: u32, prob: f32) -> Option<(f32, usize)> {
        let mut best: Option<(f32, usize)> = None;
        let ok = if tb.fz.0 == 0 { 15 } else { let mut x4 = [0u64; 4]; let mut r4 = [0u32; 4]; for d in 0..4 { (x4[d], r4[d]) = self.t().mv(s, d); } Self::fz_ok(tb.fz, s, &x4, &r4) };
        let (mut ms, mut mn) = (0.0f64, 0u32);
        for d in 0..4 { if ok >> d & 1 == 0 { continue; } let (x, r) = self.t().mv(s, d); if x == s { continue; }
            let v = r as f32 + self.fchance(tb, x, depth, prob); ms += v as f64; mn += 1;
            if best.map_or(true, |(bv, _)| v > bv) { best = Some((v, d)); } }
        if mn > 0 { crate::search::LASTMEAN.with(|m| m.set((ms / mn as f64, crate::search::lamgate(s, mn)))); }
        best
    }
    fn afters(&self, s: u64, depth: u32, prob: f32) -> Vec<(u64, u32, f32)> { let mut v = Vec::with_capacity(4); for d in 0..4 { let x = self.t().mv(s, d).0; if x != s { v.push((x, depth, prob)); } } v }
    /// a new board to move: the values held for earlier boards are not needed again (their tile sums are lower), so
    /// the tables of the game stay small and in the cache of its core
    fn new_root(&self, tb: &mut Tb) { if tb.t1.len > 2048 { let (n1, n2) = (tb.t1.len, tb.t2.len); tb.t1.clear(); tb.t2.clear(); if tshrink() { tb.t1.fit(13, n1); tb.t2.fit(10, n2); } } }
    /// the 3-ply record of board b, computed with one request to the batcher unless it is the record held
    fn root3(&self, b: u64) { if let Some((rb, _)) = &*self.m3.borrow() { if *rb == b { return; } }
        let fl = self.fl.unwrap(); let m = batch3_with(self.t(), &[b], |nodes| fl.request(if crate::cardtree::cardtree() { nodes.iter().flat_map(|&a| crate::cardtree::quad(a, 1, 1.0, 0, 0.0)).collect() } else { nodes.iter().flat_map(|&a| [a, 0]).collect() }, &self.chan)).pop().unwrap();
        *self.m3.borrow_mut() = Some((b, m)); }
    pub fn scores(&self, b: u64, ply: u32) -> [Option<f32>; 4] {
        if self.fl.is_none() || ply < 2 { return self.s.scores(b, ply); }
        { let tb = &mut *self.tb.borrow_mut(); self.sync_fz(tb); }
        if ply == 3 && self.tb.borrow().fz.0 == 0 { self.root3(b); let g = self.m3.borrow(); let m = &g.as_ref().unwrap().1; let mut o = [None; 4]; for d in 0..4 { if m.ok[d] { o[d] = Some(m.sc[d]); } } return o; }
        let tb = &mut *self.tb.borrow_mut(); self.new_root(tb);
        self.ensure(tb, &self.afters(b, ply - 1, 1.0));
        let mut o = [None; 4];
        for d in 0..4 { let (x, r) = self.t().mv(b, d); if x != b { o[d] = Some(r as f32 + self.fchance(tb, x, ply - 1, 1.0)); } }
        o
    }
    pub fn choose_v(&self, b: u64, ply: u32) -> Option<(u64, u32, usize, f32)> {
        if self.fl.is_none() || ply < 2 { return self.s.choose_v(b, ply); }
        { let tb = &mut *self.tb.borrow_mut(); self.sync_fz(tb); }
        if ply == 3 && self.tb.borrow().fz.0 == 0 { self.root3(b); let g = self.m3.borrow(); let m = &g.as_ref().unwrap().1; return m.best().map(|d| (m.x[d], m.r[d], d, m.sc[d])); }
        let tb = &mut *self.tb.borrow_mut(); self.new_root(tb);
        self.ensure(tb, &self.afters(b, ply - 1, 1.0));
        self.fbest(tb, b, ply - 1, 1.0).map(|(v, d)| { let (x, r) = self.t().mv(b, d); (x, r, d, v) })
    }
    pub fn choose(&self, b: u64, ply: u32) -> Option<(u64, u32, usize)> {
        if self.fl.is_none() || ply < 2 { return self.s.choose(b, ply); }
        self.choose_v(b, ply).map(|(x, r, d, _)| (x, r, d))
    }
    pub fn state_v(&self, s: u64, ply: u32, depth: u32) -> Option<f32> {
        if self.fl.is_none() || depth == 0 { return self.s.state_v(s, ply, depth); }
        self.state_p(s, depth, 1.0)
    }
    /// the value of board s with `depth` chance layers, reached with probability `prob` (it matters only under pruning)
    fn state_p(&self, s: u64, depth: u32, prob: f32) -> Option<f32> {
        { let tb = &mut *self.tb.borrow_mut(); self.sync_fz(tb); }
        // a board that is one new tile after a move of the board just searched at 3 plies: its value is in the record
        if depth == 1 { if let Some((_, m)) = &*self.m3.borrow() { if let Some(d) = m.parent_of(s) { let k = m.slot(d, s); return if m.dead[d] >> k & 1 != 0 { None } else { Some(m.fb[d][k]) }; } } }
        let tb = &mut *self.tb.borrow_mut();
        self.ensure(tb, &self.afters(s, depth, prob));
        self.fbest(tb, s, depth, prob).map(|(v, _)| v)
    }
    pub fn state_vp(&self, s: u64, ply: u32, depth: u32, prob: f32) -> Option<f32> {
        if self.fl.is_none() || depth == 0 { return self.s.state_vp(s, ply, depth, prob); }
        self.state_p(s, depth, prob)
    }
    pub fn after_v(&self, a: u64, ply: u32, depth: u32) -> f32 {
        if self.fl.is_none() { return self.s.after_v(a, ply, depth); }
        assert!(depth >= 1); let tb = &mut *self.tb.borrow_mut(); self.sync_fz(tb); self.ensure(tb, &[(a, depth, 1.0)]); self.fchance(tb, a, depth, 1.0)
    }
    /// a hint before luck values every new tile on the afterstate `x` with `state_vp(x + tile, ply, depth, ..)`: one
    /// request for all of them in place of one per tile (needed when a table chose the move and no search ran on the board)
    pub fn prepare_after(&self, x: u64, depth: u32) {
        if self.fl.is_none() || depth == 0 { return; }
        let mut roots = Vec::new(); let ne = count_empty(x) as f64;   // the probabilities luck passes to state_vp: (p / ne) as f32
        for i in 0..16 { if (x >> (4 * i)) & 0xF != 0 { continue; } for (tile, p) in [(1u64, 0.9f64), (2u64, 0.1f64)] { roots.extend(self.afters(x | tile << (4 * i), depth, (p / ne) as f32)); } }
        let tb = &mut *self.tb.borrow_mut(); self.sync_fz(tb); self.ensure(tb, &roots);
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Games as coroutines (2026-11-18): the same games in flight without one sleeping thread per game.
//
// With one thread per game, every move costs a sleep and a wake-up of a thread (about 13 microseconds of system time on
// this machine, more than the search work left on the CPU). Here each worker thread runs many games, each on its own
// small stack. A game that needs values from the GPU leaves its list of nodes and switches (in user space, glibc
// swapcontext) to the next game of its worker; when every game of the worker waits, the worker sends one request for
// all of them and resumes them. The game code is the closure luck already has: nothing in it changes.
// ---------------------------------------------------------------------------------------------------------------------
extern "C" {
    fn getcontext(ucp: *mut u8) -> i32;
    fn makecontext(ucp: *mut u8, func: extern "C" fn(), argc: i32, ...);
    fn swapcontext(oucp: *mut u8, ucp: *const u8) -> i32;
    #[link_name = "mmap"] fn co_mmap(addr: *mut core::ffi::c_void, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut core::ffi::c_void;
    #[link_name = "munmap"] fn co_munmap(addr: *mut core::ffi::c_void, len: usize) -> i32;
    fn mprotect(addr: *mut u8, len: usize, prot: i32) -> i32;
}
const CTX_BYTES: usize = 4096;      // room for glibc's ucontext_t (under 1 KiB on x86-64)
const CO_STACK: usize = 2 << 20;    // 2 MiB of address space per game (the stack of a rayon thread), touched only as far as it is used; one guard page under it
#[repr(C, align(64))] struct Ctx([u8; CTX_BYTES]);
struct Co { ctx: Box<Ctx>, stack: *mut u8, job: Option<Box<dyn FnOnce()>>, done: bool, pending: Option<Vec<u64>>, reply: Option<Vec<f32>> }
thread_local! { static CUR: std::cell::Cell<*mut Co> = const { std::cell::Cell::new(std::ptr::null_mut()) };
                static SCHED: std::cell::Cell<*mut u8> = const { std::cell::Cell::new(std::ptr::null_mut()) }; }
extern "C" fn co_entry() {
    let co = CUR.with(|c| c.get());
    let job = unsafe { (*co).job.take().unwrap() };
    job();
    unsafe { (*co).done = true; }
    // returning switches to uc_link, the scheduler of this worker
}
/// called by a game: leave the nodes, run the other games, come back with the values. None when the caller is not a coroutine.
fn co_request(nodes: Vec<u64>) -> Result<Vec<f32>, Vec<u64>> {
    let co = CUR.with(|c| c.get());
    if co.is_null() { return Err(nodes); }
    // the freeze of technique T1 (search::FREEZE) is a thread-local that luck sets per board; the games of a worker share the thread,
    // so each game keeps its own across the switch (2026-11-20)
    let fz = crate::search::FREEZE.with(|f| f.get());
    unsafe { (*co).pending = Some(nodes); swapcontext((*co).ctx.0.as_mut_ptr(), SCHED.with(|s| s.get())); crate::search::FREEZE.with(|f| f.set(fz)); Ok((*co).reply.take().expect("a game was resumed without its values")) }
}
struct SendPtr<T>(*mut T);
unsafe impl<T> Send for SendPtr<T> {}
unsafe impl<T> Sync for SendPtr<T> {}
/// Run `f(g)` for g in 0..games and return the results in order. With a flight: `workers` threads, each with up to
/// `per_worker` games as coroutines (K of --gpuflight divided by the CPUs of the process). Without: the rayon pool, as before.
pub fn par_games<R: Send, F: Fn(u64) -> R + Sync + Send>(games: u64, fl: Option<&Flight>, f: F) -> Vec<R> {
    use rayon::prelude::*;
    let Some(fl) = fl else { return (0..games).into_par_iter().map(f).collect(); };
    let k: usize = { let a: Vec<String> = std::env::args().collect(); a.iter().position(|x| x == "--gpuflight").map_or(256, |i| a[i + 1].parse().unwrap()) };
    // per worker at most its share of the games (speed agent, 2026-11-20 08:00). Before, a worker took up to K / workers games, so
    // with 64 games and --gpuflight 256 the first worker to start could take all 64 and the others ended at once: the run then
    // played on one thread, 2.3 times slower (the slow runs of 2026-11-19 and 20). Which worker plays a game changes no byte.
    let workers = cores().max(1); let per = (k / workers).max(1).min((games as usize + workers - 1) / workers).max(1);
    let mut out: Vec<Option<R>> = (0..games).map(|_| None).collect();
    let outp = SendPtr(out.as_mut_ptr()); let next = std::sync::atomic::AtomicU64::new(0); let (fr, outr, nextr) = (&f, &outp, &next);
    std::thread::scope(|sc| { for _ in 0..workers { sc.spawn(move || {
        let mut sched = Box::new(Ctx([0; CTX_BYTES])); SCHED.with(|s| s.set(sched.0.as_mut_ptr()));
        // v22 (speed agent, 2026-11-20): the games of a worker in G2048_PIPE groups (default 2) that take turns. A group's request is
        // sent without a wait, and the worker plays the next group while the card serves it. Before, the worker played all its games,
        // sent one request and blocked, so the workers fell into step with the server and the card and the CPU took turns. Each
        // game gets the same values in the same order, so the bytes do not change. G2048_PIPE=1 is the old loop.
        // G2048_PIPEAUTO=SUM:FRAC (architecture agent, 2026-11-21): four groups of games; while less than FRAC of the games that
        // ask have a tile sum of SUM or more, the groups go two by two (0 with 1, 2 with 3: one request each pair, as PIPE 2),
        // else one by one (as PIPE 4). Which games share a request changes no value, so the bytes are those of PIPE 2.
        let auto: Option<(u64, f64)> = std::env::var("G2048_PIPEAUTO").ok().map(|v| { let (x, y) = v.split_once(':').expect("G2048_PIPEAUTO=SUM:FRAC"); (x.parse().unwrap(), y.parse().unwrap()) });
        let groups: usize = if auto.is_some() { 4 } else { std::env::var("G2048_PIPE").ok().and_then(|v| v.parse().ok()).unwrap_or(2).clamp(1, 8) };
        let per_g = (per + groups - 1) / groups;
        let mut grp: Vec<Vec<Box<Co>>> = (0..groups).map(|_| Vec::new()).collect();
        let mut wait: Vec<Option<(Receiver<Vec<f32>>, Vec<(usize, Vec<usize>)>)>> = (0..groups).map(|_| None).collect();
        let mut link: Vec<Option<usize>> = vec![None; groups];
        let mut free_stacks: Vec<*mut u8> = Vec::new(); let mut gi = 0usize;
        let (mut wide, mut late, mut asked) = (false, 0u64, 0u64);
        let tsum = |x: u64| -> u64 { (0..16).map(|i| { let v = (x >> (4 * i)) & 15; if v == 0 { 0 } else { 1u64 << v } }).sum() };
        loop {
            if gi == 0 { if let Some((_, fr)) = auto { if asked > 0 { wide = late as f64 >= fr * asked as f64; PIPEAUTO_WIDE.fetch_add(wide as u64, std::sync::atomic::Ordering::Relaxed); PIPEAUTO_CYC.fetch_add(1, std::sync::atomic::Ordering::Relaxed); } late = 0; asked = 0; } }
            let unit: Vec<usize> = if auto.is_none() || wide || gi % 2 == 1 || gi + 1 >= groups { vec![gi] } else { vec![gi, gi + 1] };
            // the replies to the requests that hold these groups
            for &g in &unit { if let Some(h) = link[g] { if let Some((rx, mem)) = wait[h].take() { let v = rx.recv().unwrap(); let mut off = 0;
                for (mg, lens) in &mem { link[*mg] = None; for (co, &n) in grp[*mg].iter_mut().zip(lens) { co.reply = Some(v[off..off + n].to_vec()); off += n; }
                    for co in grp[*mg].iter_mut() { co.pending = None; } } } } }
            let mut all: Vec<u64> = Vec::new(); let mut mem: Vec<(usize, Vec<usize>)> = Vec::new();
            for &g in &unit {
            let cos = &mut grp[g];
            // start games until this group holds `per_g` of them
            while cos.len() < per_g { let g = nextr.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if g >= games { break; }
                let stack = free_stacks.pop().unwrap_or_else(|| unsafe { let p = co_mmap(std::ptr::null_mut(), CO_STACK + 4096, 3, 0x22 | 0x4000, -1, 0) as *mut u8; assert!(p as isize != -1, "no memory for a game stack"); mprotect(p, 4096, 0); p.add(4096) });
                let job: Box<dyn FnOnce() + '_> = Box::new(move || { let r = fr(g); unsafe { outr.0.add(g as usize).write(Some(r)); } });
                let job: Box<dyn FnOnce()> = unsafe { std::mem::transmute(job) };   // it runs and ends inside this scope
                let mut co = Box::new(Co { ctx: Box::new(Ctx([0; CTX_BYTES])), stack, job: Some(job), done: false, pending: None, reply: None });
                unsafe { let c = co.ctx.0.as_mut_ptr(); getcontext(c);
                    // ucontext_t on x86-64 Linux: uc_link at byte 8, uc_stack.ss_sp at 16, uc_stack.ss_size at 32
                    (c.add(8) as *mut *mut u8).write(sched.0.as_mut_ptr()); (c.add(16) as *mut *mut u8).write(stack); (c.add(32) as *mut usize).write(CO_STACK);
                    makecontext(c, co_entry, 0); }
                cos.push(co); }
            if !cos.is_empty() {
                for co in cos.iter_mut() { if co.pending.is_some() && co.reply.is_none() { continue; }
                    CUR.with(|c| c.set(&mut **co as *mut Co));
                    unsafe { swapcontext(sched.0.as_mut_ptr(), co.ctx.0.as_ptr()); }
                    CUR.with(|c| c.set(std::ptr::null_mut())); }
                let mut i = 0; while i < cos.len() { if cos[i].done { let co = cos.swap_remove(i); free_stacks.push(co.stack); } else { i += 1; } }
                let mut lens: Vec<usize> = Vec::with_capacity(cos.len());
                for co in cos.iter_mut() { let p = co.pending.take().expect("a game that neither ended nor asked"); lens.push(p.len() / wire().1);
                    if auto.is_some() && !p.is_empty() { asked += 1; if let Some((sm, _)) = auto { if tsum(p[0]) >= sm { late += 1; } } }
                    all.extend_from_slice(&p); co.pending = Some(Vec::new()); }
                mem.push((g, lens));
            } }
            if !all.is_empty() { fl.batches.fetch_add(1, std::sync::atomic::Ordering::Relaxed); fl.nodes.fetch_add((all.len() / wire().1) as u64, std::sync::atomic::Ordering::Relaxed);
                for (mg, _) in &mem { link[*mg] = Some(unit[0]); }
                wait[unit[0]] = Some((fl.gpu.send(wire().0, all), mem)); }
            else { for (mg, _) in &mem { for co in grp[*mg].iter_mut() { co.reply = Some(Vec::new()); co.pending = None; } } }
            // a worker ends only when no game is left to start (architecture agent, 2026-11-23, the networks agent's defect report): games
            // that never ask the card (every board on a CPU searcher, --cfull 0:16:P) end in their first turn, so the groups were all empty
            // after one turn and every worker left with games unstarted ("a game did not finish" after 8 of 16 games on two workers)
            if grp.iter().all(|g| g.is_empty()) && wait.iter().all(|w| w.is_none()) && nextr.load(std::sync::atomic::Ordering::Relaxed) >= games { break; }
            gi = (gi + unit.len()) % groups;
        }
        for s in free_stacks { unsafe { co_munmap(s.sub(4096) as *mut core::ffi::c_void, CO_STACK + 4096); } }
        SCHED.with(|s| s.set(std::ptr::null_mut())); drop(sched);
    }); } });
    out.into_iter().map(|x| x.expect("a game did not finish")).collect()
}
