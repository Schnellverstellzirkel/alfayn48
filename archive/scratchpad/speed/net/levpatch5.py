import sys
root = sys.argv[1]
k = root + '/kernels/fastleaf.cu'
ks = open(k).read()
assert 'd2_cnt' not in ks
ks += r'''
// G2048_LEV bits 64 + 128 (architecture agent, 2026-11-24): chance nodes of depth 2 on the card. fzm[i] is the freeze word of
// ch_insert_cz with the flag of a depth-2 node in bit 31 (ignored here). d2_cnt counts the depth-1 children of each node (every
// (empty cell, tile, move) that the freeze keeps; when it keeps none, every legal move, as Search::fz_ok); ch_scan_a and ch_scan_b
// make the offsets; d2_list writes the children with their freeze word and notes in cref (1 + index among the children, 0 = no
// move) and crew, at the slots of ch_insert_cz (4 * (node * 32 + cell * 2 + tile - 1) + move); d2_comb sums a node from the values
// of its children, in the order and with the roundings of GS::ensure_tape: the best move with f32 r + v, strictly greater wins,
// 0.9 or 0.1 times the best in double, divided by the empty cells in double, then to float.
__device__ __forceinline__ u32 d2_ok(u64 s, u64 fz, u32 fzr, u64 *xs, u32 *rs) {
    u32 legal = 0, ok = 0;
    for (int d = 0; d < 4; d++) {
        u32 r = 0; u64 x = move_board(s, d, r, nullptr, nullptr); xs[d] = x; rs[d] = r;
        if (x == s) continue;
        legal |= 1u << d; if (((x ^ s) & fz) == 0 || r >= fzr) ok |= 1u << d;
    }
    if (fz == 0 || ok == 0) ok = legal;
    return ok;
}
__device__ __forceinline__ void d2_fz(u64 m, u64 &fz, u32 &fzr) { fz = 0; fzr = (u32)(m >> 32); for (int q = 0; q < 16; q++) if ((m >> q) & 1) fz |= 0xFULL << (4 * q); }
extern "C" __global__ void d2_cnt(const u64 *__restrict__ b, int n, const u64 *__restrict__ fzm, u32 *cnt) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = b[i], fz; u32 fzr; d2_fz(fzm[i], fz, fzr);
    u32 tot = 0; u64 xs[4]; u32 rs[4];
    for (int c = 0; c < 16; c++) { if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) tot += __popc(d2_ok(a | ((u64)t << (4 * c)), fz, fzr, xs, rs)); }
    cnt[i] = tot;
}
extern "C" __global__ void d2_list(const u64 *__restrict__ b, int n, const u64 *__restrict__ fzm, const u32 *__restrict__ off,
                                   u64 *chb, u64 *chf, u32 *cref, u32 *crew) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 m = fzm[i], a = b[i], fz; u32 fzr; d2_fz(m, fz, fzr); u64 w0 = m & ~(1ULL << 31);
    u32 o = off[i]; u64 xs[4]; u32 rs[4];
    for (int c = 0; c < 16; c++) { if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            u32 ok = d2_ok(a | ((u64)t << (4 * c)), fz, fzr, xs, rs);
            size_t base = 4 * ((size_t)i * 32 + c * 2 + (t - 1));
            for (int d = 0; d < 4; d++) {
                if ((ok >> d) & 1) { chb[o] = xs[d]; chf[o] = w0; cref[base + d] = o + 1; crew[base + d] = rs[d]; o++; }
                else { cref[base + d] = 0; crew[base + d] = 0; }
            }
        }
    }
}
extern "C" __global__ void d2_comb(const u64 *__restrict__ b, int n, const float *__restrict__ vals, int n1,
                                   const u32 *__restrict__ cref, const u32 *__restrict__ crew, float *out) {
    int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    u64 a = b[i]; int ne = 0;
    for (int c = 0; c < 16; c++) ne += ((a >> (4 * c)) & 0xF) == 0;
    double sum = 0.0;
    for (int c = 0; c < 16; c++) {
        if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            size_t base = 4 * ((size_t)i * 32 + c * 2 + (t - 1));
            float best = 0.f; bool any = false;
            for (int d = 0; d < 4; d++) {
                u32 m = cref[base + d];
                if (!m) continue;
                float v = (float)crew[base + d] + vals[n1 + m - 1];
                if (!any || v > best) { best = v; any = true; }
            }
            sum += (t == 1 ? 0.9 : 0.1) * (double)best;
        }
    }
    out[i] = (float)(sum / ne);
}
'''
open(k, 'w').write(ks)
p = root + '/src/fastgpu.rs'
s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, (s.count(old), old[:100])
    s = s.replace(old, new)
rep('"ch_insert_c", "ch_insert_cz"], &o)?;', '"ch_insert_c", "ch_insert_cz", "d2_cnt", "d2_list", "d2_comb"], &o)?;')
rep('''    let mut tbl: Option<crate::board::Tables> = None;''', '''    let mut tbl: Option<crate::board::Tables> = None;
    // G2048_LEV bit 128: the buffers of the depth-2 nodes on the card
    let (mut d2cap, mut d2b, mut d2f, mut dcnt3, mut dcref, mut dcrew, mut dout2) = (0usize, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let (mut chcap, mut dch, mut dchf) = (0usize, 0u64, 0u64); let dtot3 = cu.alloc(1024 * 4)?;''')
rep('''            let mut d2: Vec<(usize, Vec<(u32, [u32; 4], [u32; 4])>)> = Vec::new();
            if kind == 1 && fzv.iter().any(|&w| w & D2F != 0) { let tbl = tbl.get_or_insert_with(crate::board::Tables::new);''',
'''            let mut d2: Vec<(usize, Vec<(u32, [u32; 4], [u32; 4])>)> = Vec::new();
            // bit 128: the depth-2 nodes leave the list and their children are made on the card (d2_cnt, scan, d2_list); the list is
            // then the depth-1 nodes followed by the children, and d2_comb sums the depth-2 nodes when the list fits one part
            let mut d2c: Option<(Vec<usize>, Vec<usize>, Vec<u64>, usize)> = None; let orig_n = all.len();
            if kind == 1 && lev() & 128 != 0 && fzv.iter().any(|&w| w & D2F != 0) {
                let (mut pos1, mut pos2, mut a1, mut f1, mut b2, mut f2) = (Vec::with_capacity(all.len()), Vec::new(), Vec::with_capacity(all.len()), Vec::with_capacity(all.len()), Vec::new(), Vec::new());
                for i in 0..all.len() { if fzv[i] & D2F != 0 { pos2.push(i); b2.push(all[i]); f2.push(fzv[i]); } else { pos1.push(i); a1.push(all[i]); f1.push(fzv[i]); } }
                let n2 = b2.len(); let pn2 = (n2 + 1023) / 1024 * 1024; assert!(pn2 / 1024 <= 1024, "G2048_LEV 128: more than 2^20 depth-2 nodes in one request");
                if pn2 > d2cap { if d2cap > 0 { for q in [d2b, d2f, dcnt3, dcref, dcrew, dout2] { cu.free(q); } } d2cap = pn2;
                    d2b = cu.alloc(pn2 * 8)?; d2f = cu.alloc(pn2 * 8)?; dcnt3 = cu.alloc(pn2 * 4)?; dcref = cu.alloc(pn2 * 128 * 4)?; dcrew = cu.alloc(pn2 * 128 * 4)?; dout2 = cu.alloc(pn2 * 4)?; }
                cu.upload(d2b, &b2)?; cu.upload(d2f, &f2)?; cu.zero(dcnt3, pn2 * 4)?;
                let n2i = n2 as i32; let g2 = ((n2 + 127) / 128) as u32; let nb = (pn2 / 1024) as u32;
                cu.launch(&ks[22], g2, 128, 0, &mut args!(d2b, n2i, d2f, dcnt3))?;
                cu.launch(&ks[15], nb, 1024, 0, &mut args!(dcnt3, dtot3))?; cu.launch(&ks[16], nb, 1024, 0, &mut args!(dcnt3, dtot3))?;
                let mut tt = vec![0u32; nb as usize]; cu.download(dtot3, &mut tt)?; let nc: usize = tt.iter().map(|&x| x as usize).sum();
                if nc.max(1) > chcap { if chcap > 0 { cu.free(dch); cu.free(dchf); } chcap = nc.max(1).next_power_of_two(); dch = cu.alloc(chcap * 8)?; dchf = cu.alloc(chcap * 8)?; }
                cu.launch(&ks[23], g2, 128, 0, &mut args!(d2b, n2i, d2f, dcnt3, dch, dchf, dcref, dcrew))?;
                let n1 = a1.len(); a1.resize(n1 + nc, 0); f1.resize(n1 + nc, 0);
                if nc > 0 { cu.download(dch, &mut a1[n1..])?; cu.download(dchf, &mut f1[n1..])?; }
                all = a1; fzv = f1; d2c = Some((pos1, pos2, b2, n1));
            }
            else if kind == 1 && fzv.iter().any(|&w| w & D2F != 0) { let tbl = tbl.get_or_insert_with(crate::board::Tables::new);''')
rep('''            for (i, spw) in &d2 { let ne = spw.len() / 2; let mut sum = 0.0f64;''', '''            if let Some((pos1, pos2, b2, n1)) = d2c.take() { let n2 = pos2.len(); let mut out2 = vec![0f32; n2];
                if !all.is_empty() && all.len() <= chunk { let (n2i, n1i) = (n2 as i32, n1 as i32);
                    cu.launch(&ks[24], ((n2 + 127) / 128) as u32, 128, 0, &mut args!(d2b, n2i, dv, n1i, dcref, dcrew, dout2))?; cu.download(dout2, &mut out2)?; }
                else { let mut cr = vec![0u32; n2 * 128]; let mut cw = vec![0u32; n2 * 128]; if n2 > 0 { cu.download(dcref, &mut cr)?; cu.download(dcrew, &mut cw)?; }
                    for q in 0..n2 { let a = b2[q]; let ne = count_empty(a); let mut sum = 0.0f64;
                        for c in 0..16 { if (a >> (4 * c)) & 0xF != 0 { continue; } for t in 1..=2usize { let o = 4 * (q * 32 + c * 2 + (t - 1)); let mut best: Option<f32> = None;
                            for d in 0..4 { let m = cr[o + d]; if m == 0 { continue; } let vv = cw[o + d] as f32 + v[n1 + m as usize - 1]; if best.map_or(true, |b| vv > b) { best = Some(vv); } }
                            sum += (if t == 1 { 0.9f64 } else { 0.1f64 }) * best.map_or(0.0, |x| x) as f64; } }
                        out2[q] = (sum / ne as f64) as f32; } }
                let mut vf = vec![0f32; orig_n]; for (q, &pp) in pos1.iter().enumerate() { vf[pp] = v[q]; } for (q, &pp) in pos2.iter().enumerate() { vf[pp] = out2[q]; } v = vf; }
            for (i, spw) in &d2 { let ne = spw.len() / 2; let mut sum = 0.0f64;''')
open(p, 'w').write(s); print('d2 stage 2 ok')
