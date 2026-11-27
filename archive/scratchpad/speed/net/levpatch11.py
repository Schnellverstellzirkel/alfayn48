import sys
root = sys.argv[1]
k = root + '/kernels/fastleaf.cu'; ks = open(k).read()
assert 'dd_ins2' not in ks
ks += r'''
// G2048_LEV bit 1024 (with 512 and 256), architecture agent 2026-11-24: one sync in the depth-2 block instead of three. The host
// sizes the buffers from a bound (8 per empty cell of each depth-2 node), nsum puts the children count and then the unique count
// into st[0] and st[1] on the card, the dd_*2 kernels read the count from st[0], and dd_put2 adds the empty cells into st[2]; the
// host downloads st once.
extern "C" __global__ void nsum(const u32 *__restrict__ tot, int nb, unsigned long long *out) {
    __shared__ unsigned long long s[1024]; int t = threadIdx.x;
    s[t] = t < nb ? (unsigned long long)tot[t] : 0ULL; __syncthreads();
    for (int o = 512; o > 0; o >>= 1) { if (t < o) s[t] += s[t + o]; __syncthreads(); }
    if (t == 0) *out = s[0];
}
extern "C" __global__ void dd_ins2(const u64 *__restrict__ chb, const unsigned long long *st, unsigned long long *keys, u32 mask, u32 *hs) {
    int o = blockIdx.x * blockDim.x + threadIdx.x; int nc = (int)st[0];
    if (o >= nc) return;
    u64 x = chb[o]; u32 h = hslot(x, mask);
    while (true) { unsigned long long old = atomicCAS(&keys[h], 0ULL, (unsigned long long)x); if (old == 0ULL || old == x) break; h = (h + 1) & mask; }
    hs[o] = h;
}
extern "C" __global__ void dd_own2(const unsigned long long *st, const u32 *__restrict__ hs, u32 *own) {
    int o = blockIdx.x * blockDim.x + threadIdx.x; int nc = (int)st[0];
    if (o >= nc) return;
    atomicMax(&own[hs[o]], (u32)(nc - o));
}
extern "C" __global__ void dd_rep2(const u64 *__restrict__ chf, const unsigned long long *st, const u32 *__restrict__ hs, const u32 *__restrict__ own, u32 *rep, u32 *flag) {
    int o = blockIdx.x * blockDim.x + threadIdx.x; int nc = (int)st[0];
    if (o >= nc) return;
    u32 w = (u32)nc - own[hs[o]]; u32 r = chf[w] == chf[o] ? w : (u32)o;
    rep[o] = r; flag[o] = r == (u32)o;
}
extern "C" __global__ void dd_put2(const u64 *__restrict__ chb, const u64 *__restrict__ chf, const unsigned long long *st, const u32 *__restrict__ rep, const u32 *__restrict__ idx,
                                   u64 *outb, u64 *outf, u32 *map, unsigned long long *ce) {
    int o = blockIdx.x * blockDim.x + threadIdx.x; int nc = (int)st[0];
    if (o >= nc || rep[o] != (u32)o) return;
    u32 q = idx[o]; u64 x = chb[o]; outb[q] = x; outf[q] = chf[o]; map[o] = q;
    unsigned long long e = 0; for (int c = 0; c < 16; c++) e += ((x >> (4 * c)) & 0xF) == 0;
    atomicAdd(ce, e);
}
extern "C" __global__ void dd_map2(const unsigned long long *st, const u32 *__restrict__ rep, u32 *map) {
    int o = blockIdx.x * blockDim.x + threadIdx.x; int nc = (int)st[0];
    if (o >= nc) return;
    u32 r = rep[o]; if (r != (u32)o) map[o] = map[r];
}
'''
open(k, 'w').write(ks)
p = root + '/src/fastgpu.rs'; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, (s.count(old), old[:100]); s = s.replace(old, new)
rep('"dd_map", "d2_comb2"], &o)?;', '"dd_map", "d2_comb2", "nsum", "dd_ins2", "dd_own2", "dd_rep2", "dd_put2", "dd_map2"], &o)?;')
rep('let dtot3 = cu.alloc(1024 * 4)?; let dce = cu.alloc(8)?;', 'let dtot3 = cu.alloc(1024 * 4)?; let dce = cu.alloc(8)?; let dst3 = cu.alloc(24)?;')
old_dl = '''                let mut tt = vec![0u32; nb as usize]; cu.download(dtot3, &mut tt)?; let nc: usize = tt.iter().map(|&x| x as usize).sum();
                let n1 = a1.len(); d2fz = f2.iter().any(|&w| w & !D2F != 0); cu.zero(dce, 8)?;
                if lev() & 512 != 0 && lev() & 256 != 0 && nc > 0 && nc <= 1 << 20 {'''
new_dl = '''                // bit 1024: the bound on the children (8 per empty cell: 2 tiles, 4 moves) sizes the buffers, so no count is read here
                let ncmax: usize = if lev() & 1024 != 0 { b2.iter().map(|&a| 8 * crate::board::count_empty(a) as usize).sum() } else { 0 };
                let one = lev() & 1792 == 1792 && ncmax > 0 && ncmax <= 1 << 20;
                let nc: usize = if one { 0 } else { let mut tt = vec![0u32; nb as usize]; cu.download(dtot3, &mut tt)?; tt.iter().map(|&x| x as usize).sum() };
                let n1 = a1.len(); d2fz = f2.iter().any(|&w| w & !D2F != 0); cu.zero(dce, 8)?;
                if one {
                    cu.zero(dst3, 24)?; let nbi = nb as i32;
                    cu.launch(&ks[31], 1, 1024, 0, &mut args!(dtot3, nbi, dst3))?;
                    if ncmax > chcap { if chcap > 0 { cu.free(dch); cu.free(dchf); } chcap = ncmax.next_power_of_two(); dch = cu.alloc(chcap * 8)?; dchf = cu.alloc(chcap * 8)?; }
                    cu.launch(&ks[23], g2, 128, 0, &mut args!(d2b, n2i, d2f, dcnt3, dch, dchf, dcref, dcrew, dce))?;
                    let hsz = (2 * ncmax).next_power_of_two().max(1024); let pnc = (ncmax + 1023) / 1024 * 1024;
                    if hsz > ddcap { if ddcap > 0 { for q in [ddk, ddown, ddhs, ddrep, ddflag, ddmap] { cu.free(q); } } ddcap = hsz;
                        ddk = cu.alloc(hsz * 8)?; ddown = cu.alloc(hsz * 4)?; ddhs = cu.alloc(hsz * 4)?; ddrep = cu.alloc(hsz * 4)?; ddflag = cu.alloc(hsz * 4)?; ddmap = cu.alloc(hsz * 4)?; }
                    cu.zero(ddk, hsz * 8)?; cu.zero(ddown, hsz * 4)?; cu.zero(ddflag, pnc * 4)?;
                    let (hmask, gc2) = ((hsz - 1) as u32, ((ncmax + 127) / 128) as u32);
                    cu.launch(&ks[32], gc2, 128, 0, &mut args!(dch, dst3, ddk, hmask, ddhs))?;
                    cu.launch(&ks[33], gc2, 128, 0, &mut args!(dst3, ddhs, ddown))?;
                    cu.launch(&ks[34], gc2, 128, 0, &mut args!(dchf, dst3, ddhs, ddown, ddrep, ddflag))?;
                    let nbc = (pnc / 1024) as u32; let nbci = nbc as i32; let dnu = dst3 + 8; let dce3 = dst3 + 16;
                    cu.launch(&ks[15], nbc, 1024, 0, &mut args!(ddflag, dtot3))?; cu.launch(&ks[16], nbc, 1024, 0, &mut args!(ddflag, dtot3))?;
                    cu.launch(&ks[31], 1, 1024, 0, &mut args!(dtot3, nbci, dnu))?;
                    let ntmax = n1 + ncmax;
                    if ntmax > cap { cu.free(db); cu.free(dv); if dfz != 0 { cu.free(dfz); dfz = 0; } cap = ntmax.next_power_of_two(); db = cu.alloc(cap * 8)?; dv = cu.alloc(cap * 4)?; }
                    if dfz == 0 { dfz = cu.alloc(cap * 8)?; }
                    let (cb, cf) = (db + 8 * n1 as u64, dfz + 8 * n1 as u64);
                    cu.launch(&ks[35], gc2, 128, 0, &mut args!(dch, dchf, dst3, ddrep, ddflag, cb, cf, ddmap, dce3))?;
                    cu.launch(&ks[36], gc2, 128, 0, &mut args!(dst3, ddrep, ddmap))?;
                    let mut st = [0u64; 3]; cu.download(dst3, &mut st)?; let nu = st[1] as usize; let nt = n1 + nu;
                    a1.resize(nt, 0); f1.resize(nt, 0); resident = Some((n1, st[2] as usize)); dmapped = true;
                    if prof { GPROF[13].fetch_add(st[0], std::sync::atomic::Ordering::Relaxed); GPROF[14].fetch_add(nu as u64, std::sync::atomic::Ordering::Relaxed); } }
                else if lev() & 512 != 0 && lev() & 256 != 0 && nc > 0 && nc <= 1 << 20 {'''
rep(old_dl, new_dl)
open(p, 'w').write(s); print('one sync ok')
