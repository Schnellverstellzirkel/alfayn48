# data agent 2026-11-25: coverage of real free12 decisions.
#   f12cov.py real R4.npz REC.npz        store from the even games (first N of them), test on the odd ones; cross ours <-> record
#   f12cov.py dump R4.npz DUMP.u64 [K]   share of the decisions of the games with gid % K != 0 (default 10) held by a closure dump
import numpy as np, sys
def held(store, q):
    if len(store) == 0: return np.zeros(len(q), bool)
    i = np.searchsorted(store, q); i[i >= len(store)] = len(store) - 1; return store[i] == q
def thirds(g, h):
    # coverage by third of the free12 decisions of each game (early / middle / late)
    o = np.argsort(g, kind='stable'); gs = g[o]; hs = h[o]; s = np.r_[0, np.flatnonzero(np.diff(gs)) + 1, len(gs)]
    pos = np.empty(len(gs));
    for a, b in zip(s[:-1], s[1:]): pos[a:b] = (np.arange(b - a) + 0.5) / (b - a)
    return [hs[(pos >= lo) & (pos < hi)].mean() for lo, hi in ((0, 1/3), (1/3, 2/3), (2/3, 1.01))]
mode = sys.argv[1]; r = np.load(sys.argv[2]); k, g = r['keys'], r['gid']
if mode == 'real':
    ng = g.max() + 1; ev = np.flatnonzero(np.arange(ng) % 2 == 0); tq = g % 2 == 1; q, qg = k[tq], g[tq]
    print(f'ours: {ng} games, test = {np.unique(qg).size} odd games, {len(q)} decisions')
    for n in (len(ev) // 16, len(ev) // 8, len(ev) // 4, len(ev) // 2, len(ev)):
        sel = np.isin(g, ev[:n]); st = np.unique(k[sel]); h = held(st, q); t = thirds(qg, h)
        print(f'  store from {n} even games: {len(st)} keys ({len(st)*4.48/1e6:.1f} MB at 4.48 B), held {100*h.mean():.3f}% (thirds {100*t[0]:.2f} / {100*t[1]:.2f} / {100*t[2]:.2f})')
    x = np.load(sys.argv[3]); rk, rg = x['keys'], x['gid']; st = np.unique(k); h = held(st, rk); t = thirds(rg, h)
    print(f'record: {rg.max()+1} games, {len(rk)} decisions; held by the store of all our {ng} games ({len(st)} keys): {100*h.mean():.3f}% (thirds {100*t[0]:.2f} / {100*t[1]:.2f} / {100*t[2]:.2f})')
    rs = np.unique(rk); h = held(rs, k); print(f'ours held by the store of all record games ({len(rs)} keys): {100*h.mean():.3f}%')
    re = np.flatnonzero(np.arange(rg.max() + 1) % 2 == 0); st = np.unique(rk[np.isin(rg, re)]); tq = rg % 2 == 1; h = held(st, rk[tq]); t = thirds(rg[tq], h)
    print(f'record even -> odd: {len(st)} keys, held {100*h.mean():.3f}% (thirds {100*t[0]:.2f} / {100*t[1]:.2f} / {100*t[2]:.2f})')
else:
    K = int(sys.argv[4]) if len(sys.argv) > 4 else 10
    d = np.unique(np.fromfile(sys.argv[3], dtype='<u8')); tq = g % K != 0; h = held(d, k[tq]); t = thirds(g[tq], h)
    print(f'dump {sys.argv[3]}: {len(d)} keys ({len(d)*4.48/1e6:.1f} MB at 4.48 B); held {100*h.mean():.3f}% of {tq.sum()} decisions of {np.unique(g[tq]).size} test games (thirds {100*t[0]:.2f} / {100*t[1]:.2f} / {100*t[2]:.2f})')
