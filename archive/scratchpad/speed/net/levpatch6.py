import sys
root = sys.argv[1]
k = root + '/kernels/fastleaf.cu'; ks = open(k).read()
def krep(old, new):
    global ks
    assert ks.count(old) == 1, old[:80]; ks = ks.replace(old, new)
krep('''                                   u64 *chb, u64 *chf, u32 *cref, u32 *crew) {''', '''                                   u64 *chb, u64 *chf, u32 *cref, u32 *crew, unsigned long long *ce) {''')
krep('''    u32 o = off[i]; u64 xs[4]; u32 rs[4];
    for (int c = 0; c < 16; c++) { if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            u32 ok = d2_ok(a | ((u64)t << (4 * c)), fz, fzr, xs, rs);''', '''    u32 o = off[i]; u64 xs[4]; u32 rs[4]; unsigned long long esum = 0;
    for (int c = 0; c < 16; c++) { if ((a >> (4 * c)) & 0xF) continue;
        for (int t = 1; t <= 2; t++) {
            u32 ok = d2_ok(a | ((u64)t << (4 * c)), fz, fzr, xs, rs);
            for (int d = 0; d < 4; d++) if ((ok >> d) & 1) { for (int q = 0; q < 16; q++) esum += ((xs[d] >> (4 * q)) & 0xF) == 0; }''')
krep('''                else { cref[base + d] = 0; crew[base + d] = 0; }
            }
        }
    }
}''', '''                else { cref[base + d] = 0; crew[base + d] = 0; }
            }
        }
    }
    atomicAdd(ce, esum);   // the empty cells of the children: the size of the leaf table (G2048_LEV bit 256)
}''')
open(k, 'w').write(ks)
p = root + '/src/fastgpu.rs'; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, (s.count(old), old[:100]); s = s.replace(old, new)
rep('''    let (mut chcap, mut dch, mut dchf) = (0usize, 0u64, 0u64); let dtot3 = cu.alloc(1024 * 4)?;''',
    '''    let (mut chcap, mut dch, mut dchf) = (0usize, 0u64, 0u64); let dtot3 = cu.alloc(1024 * 4)?; let dce = cu.alloc(8)?;''')
rep('''            let mut d2c: Option<(Vec<usize>, Vec<usize>, Vec<u64>, usize)> = None; let orig_n = all.len();''',
    '''            let mut d2c: Option<(Vec<usize>, Vec<usize>, Vec<u64>, usize)> = None; let orig_n = all.len();
            // bit 256: when the list fits one part, the children are written by d2_list straight after the depth-1 nodes in db and
            // dfz (no download and upload); resident = (depth-1 nodes uploaded from the host, empty cells of the children)
            let mut resident: Option<(usize, usize)> = None; let mut d2fz = false;''')
rep('''                if nc.max(1) > chcap { if chcap > 0 { cu.free(dch); cu.free(dchf); } chcap = nc.max(1).next_power_of_two(); dch = cu.alloc(chcap * 8)?; dchf = cu.alloc(chcap * 8)?; }
                cu.launch(&ks[23], g2, 128, 0, &mut args!(d2b, n2i, d2f, dcnt3, dch, dchf, dcref, dcrew))?;
                let n1 = a1.len(); a1.resize(n1 + nc, 0); f1.resize(n1 + nc, 0);
                if nc > 0 { cu.download(dch, &mut a1[n1..])?; cu.download(dchf, &mut f1[n1..])?; }''',
'''                let n1 = a1.len(); d2fz = f2.iter().any(|&w| w & !D2F != 0); cu.zero(dce, 8)?;
                if lev() & 256 != 0 && n1 + nc > 0 && n1 + nc <= chunk { let nt = n1 + nc;
                    if nt > cap { cu.free(db); cu.free(dv); if dfz != 0 { cu.free(dfz); dfz = 0; } cap = nt.next_power_of_two(); db = cu.alloc(cap * 8)?; dv = cu.alloc(cap * 4)?; }
                    if dfz == 0 { dfz = cu.alloc(cap * 8)?; }
                    let (cb, cf) = (db + 8 * n1 as u64, dfz + 8 * n1 as u64);
                    cu.launch(&ks[23], g2, 128, 0, &mut args!(d2b, n2i, d2f, dcnt3, cb, cf, dcref, dcrew, dce))?;
                    let mut ce = [0u64; 1]; cu.download(dce, &mut ce)?; a1.resize(nt, 0); f1.resize(nt, 0); resident = Some((n1, ce[0] as usize)); }
                else {
                if nc.max(1) > chcap { if chcap > 0 { cu.free(dch); cu.free(dchf); } chcap = nc.max(1).next_power_of_two(); dch = cu.alloc(chcap * 8)?; dchf = cu.alloc(chcap * 8)?; }
                cu.launch(&ks[23], g2, 128, 0, &mut args!(d2b, n2i, d2f, dcnt3, dch, dchf, dcref, dcrew, dce))?;
                a1.resize(n1 + nc, 0); f1.resize(n1 + nc, 0);
                if nc > 0 { cu.download(dch, &mut a1[n1..])?; cu.download(dchf, &mut f1[n1..])?; } }''')
rep('''            let anyfz = kind == 1 && fzv.iter().any(|&m| m != 0);''', '''            let anyfz = kind == 1 && (d2fz || fzv.iter().any(|&m| m != 0));''')
rep('''                cu.upload(db, part)?; if anyfz { cu.upload(dfz, &fzv[pi * chunk..pi * chunk + n])?; } lap!(1);''',
    '''                if let Some((nr, _)) = resident { cu.upload(db, &part[..nr])?; if anyfz { cu.upload(dfz, &fzv[..nr])?; } }
                else { cu.upload(db, part)?; if anyfz { cu.upload(dfz, &fzv[pi * chunk..pi * chunk + n])?; } } lap!(1);''')
rep('''                    let cand: usize = part.iter().map(|&a| 8 * crate::board::count_empty(a) as usize).sum(); let size''',
    '''                    let cand: usize = match resident { Some((nr, ce)) => part[..nr].iter().map(|&a| 8 * crate::board::count_empty(a) as usize).sum::<usize>() + 8 * ce,
                        None => part.iter().map(|&a| 8 * crate::board::count_empty(a) as usize).sum() }; let size''')
open(p, 'w').write(s); print('stage 2b ok')
