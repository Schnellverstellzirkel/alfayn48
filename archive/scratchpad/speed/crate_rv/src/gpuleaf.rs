//! Leaf evaluation on the GPU for the CPU search. One server thread owns the CUDA context and the weights.
//! Search threads send batches of afterstates and block on the reply; the server joins whatever requests are
//! queued into one launch. The kernel uses value() from td.cu, the same sum in the same order as Net::v.
use crate::{args, cuda::Cuda, net::Net};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

/// (kernel: 0 = leaf value V(a), 1 = one chance layer E_tile max_move (r + V), boards, reply)
type Req = (usize, Vec<u64>, Sender<Vec<f32>>);
pub struct GpuLeaf { tx: Mutex<Sender<Req>> }

impl GpuLeaf {
    pub fn start(net: &Net, net_name: &str) -> anyhow::Result<Self> {
        let (tx, rx) = channel::<Req>();
        let (ready_tx, ready_rx) = channel::<anyhow::Result<()>>();
        let w = net.w.to_vec(); let stages = net.stages;
        let pats: Vec<String> = crate::net::patterns(net_name).iter().map(|s| s.to_string()).collect();
        std::thread::spawn(move || {
            if let Err(e) = serve(w, stages, pats, rx, &ready_tx) { let _ = ready_tx.send(Err(e)); }
        });
        ready_rx.recv()??;
        Ok(GpuLeaf { tx: Mutex::new(tx) })
    }
    /// values of the boards, in order: kind 0 = V(a), kind 1 = the search's chance(a, 1)
    pub fn eval(&self, kind: usize, boards: Vec<u64>) -> Vec<f32> {
        if boards.is_empty() { return vec![]; }
        let (rtx, rrx) = channel();
        self.tx.lock().unwrap().send((kind, boards, rtx)).unwrap();
        rrx.recv().unwrap()
    }
}

const KERNEL: &str = r#"
extern "C" __global__ void leaf_values(const float *__restrict__ W, const u64 *__restrict__ b, float *out, int n) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < n) out[i] = value(W, b[i]);
}
// the search's chance(a, 1): mean over the new tile of the best (reward + V) over the legal moves,
// summed in double in the same cell and tile order as Search::chance_raw
extern "C" __global__ void chance1_values(const float *__restrict__ W, const u64 *__restrict__ b, float *out, int n) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = b[i];
    int ne = 0;
    for (int c = 0; c < 16; c++) ne += ((a >> (4 * c)) & 0xF) == 0;
    if (ne == 0) { out[i] = value(W, a); return; }
    double sum = 0.0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            u64 s = a | ((u64)t << (4 * c));
            float best = 0.f; bool any = false;
            for (int d = 0; d < 4; d++) {
                u32 r = 0;
                u64 x = move_board(s, d, r, nullptr, nullptr);
                if (x == s) continue;
                float v = (float)r + value(W, x);
                if (!any || v > best) { best = v; any = true; }
            }
            sum += (t == 1 ? 0.9 : 0.1) * (double)best;
        }
    }
    out[i] = (float)(sum / ne);
}
// deduplicated version of chance1_values in three kernels: insert every child afterstate into a hash table
// (key 0 = empty slot; an afterstate always holds a tile), evaluate each distinct key once, then combine
__device__ __forceinline__ u32 hslot(u64 x, u32 mask) { return (u32)((x * 0x9E3779B97F4A7C15ULL) >> 40) & mask; }
extern "C" __global__ void ch_insert(const u64 *__restrict__ b, int n, unsigned long long *keys, u32 mask) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n * 32) return;
    u64 a = b[i >> 5]; int c = (i & 31) >> 1, t = (i & 1) + 1;
    if ((a >> (4 * c)) & 0xF) return;
    u64 s = a | ((u64)t << (4 * c));
    for (int d = 0; d < 4; d++) {
        u32 r = 0; u64 x = move_board(s, d, r, nullptr, nullptr);
        if (x == s) continue;
        u32 h = hslot(x, mask);
        while (true) {
            unsigned long long old = atomicCAS(&keys[h], 0ULL, (unsigned long long)x);
            if (old == 0ULL || old == x) break;
            h = (h + 1) & mask;
        }
    }
}
extern "C" __global__ void ch_value(const float *__restrict__ W, const unsigned long long *__restrict__ keys, float *vals, u32 size) {
    u32 i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= size) return;
    u64 x = keys[i];
    if (x) vals[i] = value(W, x);
}
__device__ __forceinline__ float hget(u64 x, const unsigned long long *__restrict__ keys, const float *__restrict__ vals, u32 mask) {
    u32 h = hslot(x, mask);
    while (keys[h] != x) h = (h + 1) & mask;
    return vals[h];
}
extern "C" __global__ void ch_combine(const float *__restrict__ W, const u64 *__restrict__ b, float *out, int n,
                                      const unsigned long long *__restrict__ keys, const float *__restrict__ vals, u32 mask) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = b[i];
    int ne = 0;
    for (int c = 0; c < 16; c++) ne += ((a >> (4 * c)) & 0xF) == 0;
    if (ne == 0) { out[i] = value(W, a); return; }
    double sum = 0.0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            u64 s = a | ((u64)t << (4 * c));
            float best = 0.f; bool any = false;
            for (int d = 0; d < 4; d++) {
                u32 r = 0;
                u64 x = move_board(s, d, r, nullptr, nullptr);
                if (x == s) continue;
                float v = (float)r + hget(x, keys, vals, mask);
                if (!any || v > best) { best = v; any = true; }
            }
            sum += (t == 1 ? 0.9 : 0.1) * (double)best;
        }
    }
    out[i] = (float)(sum / ne);
}
"#;

fn serve(w: Vec<f32>, stages: usize, pats: Vec<String>, rx: Receiver<Req>, ready: &Sender<anyhow::Result<()>>) -> anyhow::Result<()> {
    let cu = Cuda::open()?;
    let src = include_str!("../kernels/td.cu").replace("#include \"board.cuh\"", include_str!("../kernels/board.cuh")) + KERNEL;
    let ts = pats[0].len();
    let cells: Vec<String> = pats.iter().flat_map(|p| p.chars().map(|c| c.to_digit(16).unwrap().to_string())).collect();
    let mut opts = vec![format!("-DTS={ts}"), format!("-DNP={}", pats.len()), format!("-DPATS={{{}}}", cells.join(",")),
                format!("-DSTAGES={stages}"), "-DLOADW=__ldg".into()];
    // the rule of the third table, the same environment variables as net.rs and gpu_eval
    if let Ok(v) = std::env::var("G2048_SUMSPLIT") { opts.push(format!("-DSUMSPLIT={v}")); }
    if let Ok(v) = std::env::var("G2048_TIGHT") { opts.push(format!("-DTIGHT={v}")); }
    let o: Vec<&str> = opts.iter().map(|s| s.as_str()).collect();
    let ks = cu.compile(&src, &["leaf_values", "chance1_values", "ch_insert", "ch_value", "ch_combine"], &o)?;
    let dw = cu.alloc(w.len() * 4)?; cu.upload(dw, &w)?; drop(w);
    let mut cap = 1usize << 20;
    let (mut db, mut dv) = (cu.alloc(cap * 8)?, cu.alloc(cap * 4)?);
    // G2048_GPUDEDUP=0 uses the plain one-thread-per-node kernel for the last chance layer
    let dedup = std::env::var("G2048_GPUDEDUP").map_or(true, |v| v != "0");
    let (mut hcap, mut dk, mut dhv) = (0usize, 0u64, 0u64);
    ready.send(Ok(())).unwrap();
    while let Ok(first) = rx.recv() {
        let mut reqs = vec![first];
        while let Ok(r) = rx.try_recv() { reqs.push(r); }
        for kind in 0..2 {
            let mine: Vec<&Req> = reqs.iter().filter(|r| r.0 == kind).collect();
            if mine.is_empty() { continue; }
            let all: Vec<u64> = mine.iter().flat_map(|r| r.1.iter().copied()).collect();
            let n = all.len();
            if n > cap { cu.free(db); cu.free(dv); cap = n.next_power_of_two(); db = cu.alloc(cap * 8)?; dv = cu.alloc(cap * 4)?; }
            cu.upload(db, &all)?;
            let ni = n as i32;
            if kind == 1 && dedup {
                let size = (n * 64).next_power_of_two().max(1 << 16);
                if size > hcap { if hcap > 0 { cu.free(dk); cu.free(dhv); } hcap = size; dk = cu.alloc(size * 8)?; dhv = cu.alloc(size * 4)?; }
                cu.zero(dk, size * 8)?;
                let (mask, su) = ((size - 1) as u32, size as u32);
                cu.launch(&ks[2], ((n * 32 + 127) / 128) as u32, 128, 0, &mut args!(db, ni, dk, mask))?;
                cu.launch(&ks[3], ((size + 127) / 128) as u32, 128, 0, &mut args!(dw, dk, dhv, su))?;
                cu.launch(&ks[4], ((n + 127) / 128) as u32, 128, 0, &mut args!(dw, db, dv, ni, dk, dhv, mask))?;
            } else {
                cu.launch(&ks[kind], ((n + 127) / 128) as u32, 128, 0, &mut args!(dw, db, dv, ni))?;
            }
            let mut v = vec![0f32; n];
            cu.download(dv, &mut v)?;
            let mut off = 0;
            for r in mine { let m = r.1.len(); let _ = r.2.send(v[off..off + m].to_vec()); off += m; }
        }
    }
    Ok(())
}
