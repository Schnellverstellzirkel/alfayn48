# data agent 2026-11-25: misscov.py on architecture's uni6x set that matters: table-3 lines on the reference path, not shadowed (no table-1
# line on the same GAME and MOVE); free = INSET 1, costly = INSET 0. Writes the keys (least of the 8 turns) to u6miss_ref.u64 / .kind
import numpy as np
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/misscov.py').read().split("def load(path)")[0])
ins = np.array([r[5] for r in rows]); t1 = set((g, m) for t, g, m in zip(tab, game, mv) if t == 1)
sh = np.array([(t == 3) and ((g, m) in t1) for t, g, m in zip(tab, game, mv)])
sel = (tab == 3) & ref & ~sh; print('uni6x set that matters:', sel.sum(), 'lines,', int((sel & (ins == 1)).sum()), 'free,', int((sel & (ins == 0)).sum()), 'costly; shadowed', int(sh.sum()))
k = key[sel]; c = ins[sel] == 0; o = np.argsort(k); k[o].astype('<u8').tofile(S + '/u6miss_ref.u64'); c[o].astype('u1').tofile(S + '/u6miss_ref.costly')
d = sm[sel] - 30720
def load(path): x = np.memmap(path, dtype=np.dtype([('b', '<u8'), ('m', 'u1')]), mode='r'); return np.array(x['b'])
def held(st, q): i = np.searchsorted(st, q); i[i >= len(st)] = len(st) - 1; return st[i] == q
for nm in ['u6m_A9999.mask9', 'u6m_D.mask9']:
    st = load(S + '/' + nm); h = held(st, k)
    print(f'{nm}: holds {h.sum()} of {len(k)} (free {h[~c].sum()} of {(~c).sum()}, costly {h[c].sum()} of {c.sum()}); by sum above 30720: ' + ', '.join(f'{lo}..{hi}: {h[(d>=lo)&(d<hi)].sum()} of {((d>=lo)&(d<hi)).sum()}' for lo, hi in ((0,16),(16,256),(256,99999))))
    del st
