import sys
root = sys.argv[1]
k = root + '/kernels/fastleaf.cu'; ks = open(k).read()
assert 'dd_ins' not in ks
ks += r'''
// G2048_LEV bit 512 (with 256): the children of the depth-2 nodes are made unique before the depth-1 pass. dd_ins puts each child
// board in a hash (slot in hs); dd_own keeps the first child of each board (atomicMax of nc - o); dd_rep maps a child to that first
// child when their freeze words are equal, else to itself (so equal boards under different freezes stay apart); ch_scan numbers the
// kept children; dd_put writes them after the depth-1 nodes and counts their empty cells; dd_map maps every child to its number.
extern "C" __global__ void dd_ins(const u64 *__restrict__ chb, int nc, unsigned long long *keys, u32 mask, u32 *hs) {
    int o = blockIdx.x * blockDim.x + threadIdx.x;
    if (o >= nc) return;
    u64 x = chb[o]; u32 h = hslot(x, mask);
    while (true) { unsigned long long old = atomicCAS(&keys[h], 0ULL, (unsigned long long)x); if (old == 0ULL || old == x) break; h = (h + 1) & mask; }
    hs[o] = h;
}
extern "C" __global__ void dd_own(int nc, const u32 *__restrict__ hs, u32 *own) {
    int o = blockIdx.x * blockDim.x + threadIdx.x;
    if (o >= nc) return;
    atomicMax(&own[hs[o]], (u32)(nc - o));
}
extern "C" __global__ void dd_rep(const u64 *__restrict__ chf, int nc, const u32 *__restrict__ hs, const u32 *__restrict__ own, u32 *rep, u32 *flag) {
    int o = blockIdx.x * blockDim.x + threadIdx.x;
    if (o >= nc) return;
    u32 w = (u32)nc - own[hs[o]]; u32 r = chf[w] == chf[o] ? w : (u32)o;
    rep[o] = r; flag[o] = r == (u32)o;
}
extern "C" __global__ void dd_put(const u64 *__restrict__ chb, const u64 *__restrict__ chf, int nc, const u32 *__restrict__ rep, const u32 *__restrict__ idx,
                                  u64 *outb, u64 *outf, u32 *map, unsigned long long *ce) {
    int o = blockIdx.x * blockDim.x + threadIdx.x;
    if (o >= nc || rep[o] != (u32)o) return;
    u32 q = idx[o]; u64 x = chb[o]; outb[q] = x; outf[q] = chf[o]; map[o] = q;
    unsigned long long e = 0; for (int c = 0; c < 16; c++) e += ((x >> (4 * c)) & 0xF) == 0;
    atomicAdd(ce, e);
}
extern "C" __global__ void dd_map(int nc, const u32 *__restrict__ rep, u32 *map) {
    int o = blockIdx.x * blockDim.x + threadIdx.x;
    if (o >= nc) return;
    u32 r = rep[o]; if (r != (u32)o) map[o] = map[r];
}
extern "C" __global__ void d2_comb2(const u64 *__restrict__ b, int n, const float *__restrict__ vals, int n1,
                                    const u32 *__restrict__ cref, const u32 *__restrict__ crew, const u32 *__restrict__ map, float *out) {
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
                float v = (float)crew[base + d] + vals[n1 + map[m - 1]];
                if (!any || v > best) { best = v; any = true; }
            }
            sum += (t == 1 ? 0.9 : 0.1) * (double)best;
        }
    }
    out[i] = (float)(sum / ne);
}
'''
open(k, 'w').write(ks)
p = root + '/src/fastgpu.rs'; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, (s.count(old), old[:100]); s = s.replace(old, new)
rep('"d2_cnt", "d2_list", "d2_comb"], &o)?;', '"d2_cnt", "d2_list", "d2_comb", "dd_ins", "dd_own", "dd_rep", "dd_put", "dd_map", "d2_comb2"], &o)?;')
rep('let dtot3 = cu.alloc(1024 * 4)?; let dce = cu.alloc(8)?;', '''let dtot3 = cu.alloc(1024 * 4)?; let dce = cu.alloc(8)?;
    let (mut ddcap, mut ddk, mut ddown, mut ddhs, mut ddrep, mut ddflag, mut ddmap) = (0usize, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);''')
rep('''            let mut resident: Option<(usize, usize)> = None; let mut d2fz = false;''', '''            let mut resident: Option<(usize, usize)> = None; let mut d2fz = false; let mut dmapped = false;''')
rep('''                if lev() & 256 != 0 && n1 + nc > 0 && n1 + nc <= chunk { let nt = n1 + nc;''', '''                if lev() & 512 != 0 && lev() & 256 != 0 && nc > 0 && nc <= 1 << 20 && n1 + nc <= chunk {
                    // the children into dch, made unique into db and dfz after the depth-1 nodes
                    if nc > chcap { if chcap > 0 { cu.free(dch); cu.free(dchf); } chcap = nc.next_power_of_two(); dch = cu.alloc(chcap * 8)?; dchf = cu.alloc(chcap * 8)?; }
                    cu.launch(&ks[23], g2, 128, 0, &mut args!(d2b, n2i, d2f, dcnt3, dch, dchf, dcref, dcrew, dce))?;
                    let hsz = (2 * nc).next_power_of_two().max(1024); let pnc = (nc + 1023) / 1024 * 1024;
                    if hsz > ddcap { if ddcap > 0 { for q in [ddk, ddown, ddhs, ddrep, ddflag, ddmap] { cu.free(q); } } ddcap = hsz;
                        ddk = cu.alloc(hsz * 8)?; ddown = cu.alloc(hsz * 4)?; ddhs = cu.alloc(hsz * 4)?; ddrep = cu.alloc(hsz * 4)?; ddflag = cu.alloc(hsz * 4)?; ddmap = cu.alloc(hsz * 4)?; }
                    cu.zero(ddk, hsz * 8)?; cu.zero(ddown, hsz * 4)?; cu.zero(ddflag, pnc * 4)?;
                    let (nci, hmask, gc2) = (nc as i32, (hsz - 1) as u32, ((nc + 127) / 128) as u32);
                    cu.launch(&ks[25], gc2, 128, 0, &mut args!(dch, nci, ddk, hmask, ddhs))?;
                    cu.launch(&ks[26], gc2, 128, 0, &mut args!(nci, ddhs, ddown))?;
                    cu.launch(&ks[27], gc2, 128, 0, &mut args!(dchf, nci, ddhs, ddown, ddrep, ddflag))?;
                    let nbc = (pnc / 1024) as u32;
                    cu.launch(&ks[15], nbc, 1024, 0, &mut args!(ddflag, dtot3))?; cu.launch(&ks[16], nbc, 1024, 0, &mut args!(ddflag, dtot3))?;
                    let mut tt2 = vec![0u32; nbc as usize]; cu.download(dtot3, &mut tt2)?; let nu: usize = tt2.iter().map(|&x| x as usize).sum();
                    let nt = n1 + nu;
                    if nt > cap { cu.free(db); cu.free(dv); if dfz != 0 { cu.free(dfz); dfz = 0; } cap = nt.next_power_of_two(); db = cu.alloc(cap * 8)?; dv = cu.alloc(cap * 4)?; }
                    if dfz == 0 { dfz = cu.alloc(cap * 8)?; }
                    let (cb, cf) = (db + 8 * n1 as u64, dfz + 8 * n1 as u64); cu.zero(dce, 8)?;
                    cu.launch(&ks[28], gc2, 128, 0, &mut args!(dch, dchf, nci, ddrep, ddflag, cb, cf, ddmap, dce))?;
                    cu.launch(&ks[29], gc2, 128, 0, &mut args!(nci, ddrep, ddmap))?;
                    let mut ce = [0u64; 1]; cu.download(dce, &mut ce)?; a1.resize(nt, 0); f1.resize(nt, 0); resident = Some((n1, ce[0] as usize)); dmapped = true;
                    if prof { GPROF[13].fetch_add(nc as u64, std::sync::atomic::Ordering::Relaxed); GPROF[14].fetch_add(nu as u64, std::sync::atomic::Ordering::Relaxed); } }
                else if lev() & 256 != 0 && n1 + nc > 0 && n1 + nc <= chunk { let nt = n1 + nc;''')
rep('''                    cu.launch(&ks[24], ((n2 + 127) / 128) as u32, 128, 0, &mut args!(d2b, n2i, dv, n1i, dcref, dcrew, dout2))?; cu.download(dout2, &mut out2)?; }''',
    '''                    if dmapped { cu.launch(&ks[30], ((n2 + 127) / 128) as u32, 128, 0, &mut args!(d2b, n2i, dv, n1i, dcref, dcrew, ddmap, dout2))?; }
                    else { cu.launch(&ks[24], ((n2 + 127) / 128) as u32, 128, 0, &mut args!(d2b, n2i, dv, n1i, dcref, dcrew, dout2))?; }
                    cu.download(dout2, &mut out2)?; }''')
open(p, 'w').write(s); print('stage 2c ok')
