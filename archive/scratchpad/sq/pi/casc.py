# casc.py (Lean 2026-11-27, coordinator 10:33 item 2): the 2048 cascade at 30720, ours against macroxue d8, from traces, same code.
# Per game that reaches tile sum 30592 with a 16384: 4 spawns and spawns on boards at 30592..30719; whether it dies in 30720..31743;
# from the first board at 30720 (k0): tiles under the 2048 there, distinct exponents, the run 1024, 512, ... present; moves to the
# 2048 merge; empty cells before the first merges making 64 and 128 after k0; empty cells of the first board at each 32 of sum;
# full-board visits (0 empty cells) in 30592..30847. Lines "SRC game won lost n4 nsp ntile ndist run m2048 e64 e128 full e@30592.."
import numpy as np, glob, sys
def nib(w, i): return ((w >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64)
def tsum(w): return sum(np.where(nib(w, i) > 0, np.int64(1) << nib(w, i), 0) for i in range(16))
def empt(w): return sum((nib(w, i) == 0).astype(np.int64) for i in range(16))
def cnt(w, e): return sum((nib(w, i) == e).astype(np.int64) for i in range(16))
GRID = list(range(30592, 30848, 32))
def games(path, d8):
    w = np.fromfile(path, '<u8'); z = np.flatnonzero(w == 0); s0 = np.concatenate([[0], z[:-1] + 1]); return w, s0, z
def run(src, files, d8, out):
    gid = 0
    for path in files:
        w, S0, E0 = games(path, d8)
        won = None if d8 else [l.startswith('1') for l in open(path.replace('.tr', '.out'))]
        for gi, (s0, e0) in enumerate(zip(S0, E0)):
            g = w[s0:e0]; B = g[0::2]; X = g[1::2]
            if len(B) < 2: continue
            sb = tsum(B)
            if sb[-1] < 30592: continue
            k1 = int(np.searchsorted(sb, 30560)); k2 = int(np.searchsorted(sb, 31744)); k2 = min(k2 + 1, len(B))
            b = B[k1:k2]; x = X[k1:min(k2, len(X))]; s = sb[k1:k2]
            if not (cnt(b[-1:], 14)[0] or (cnt(b, 14) > 0).any()): continue
            wn = bool((cnt(B[-1:], 15) > 0)[0]) if d8 else won[gi]
            lost = (not wn) and sb[-1] >= 30720 and sb[-1] < 31744
            # spawns on boards at 30592..30719: B[k+1] tile where X[k] is empty
            n4 = nsp = 0
            m = min(len(x), len(b) - 1)
            if m > 0:
                xx, bn = x[:m], b[1:m + 1]; sel = (s[:m] >= 30592) & (s[:m] < 30720)
                newv = np.zeros(m, np.int64)
                for i in range(16): newv = np.maximum(newv, np.where(nib(xx, i) == 0, nib(bn, i), 0))
                nsp = int(sel.sum()); n4 = int(((newv == 2) & sel).sum())
            k0 = np.flatnonzero(s >= 30720)
            ntile = ndist = run_ = m2048 = e64 = e128 = -1
            if len(k0):
                k0 = int(k0[0]); n0 = [int(nib(b[k0:k0 + 1], i)[0]) for i in range(16)]; small = [v for v in n0 if 0 < v < 11]
                ntile = len(small); ndist = len(set(small)); r = 0
                while (10 - r) in small: r += 1
                run_ = r
                if m > k0:
                    cb = {e: cnt(b[k0:m], e) for e in range(1, 16)}; cx = {e: cnt(x[k0:m], e) for e in range(1, 16)}
                    mexp = np.zeros(m - k0, np.int64); done = np.zeros(m - k0, bool)
                    for e in range(15, 0, -1):
                        d = (cx[e] != cb[e]) & ~done; mexp[d & (cx[e] > cb[e])] = e; done |= d
                    em = empt(b[k0:m]); j11 = np.flatnonzero(mexp == 11)
                    if len(j11):
                        m2048 = int(j11[0]); lim = m2048
                        for e, nm in ((6, 'e64'), (7, 'e128')):
                            j = np.flatnonzero(mexp[:lim + 1] == e)
                            if len(j):
                                if e == 6: e64 = int(em[j[0]])
                                else: e128 = int(em[j[0]])
            ew = empt(b); full = int(((ew == 0) & (s >= 30592) & (s < 30848)).sum())
            eg = [int(ew[np.searchsorted(s, q)]) if np.searchsorted(s, q) < len(s) else -1 for q in GRID]
            out.write(f"{src} {gid + gi} {int(wn)} {int(lost)} {n4} {nsp} {ntile} {ndist} {run_} {m2048} {e64} {e128} {full} " + " ".join(map(str, eg)) + "\n")
        gid += len(S0); print(src, path.split('/')[-1], gid, file=sys.stderr, flush=True)
if __name__ == "__main__":
    L = '/mnt/steamlibrary/g2048math/lean_sq'; T = '/mnt/steamlibrary/g2048math/traces/base'
    with open(f'{L}/casc.txt', 'w') as out:
        run('d8', sorted(glob.glob('/mnt/steamlibrary/g2048math/macroxue/run/mx_d8_n*.bin')), True, out)
        ours = sorted(glob.glob(f'{T}/c_a81d905e0877_empty_4000_?.tr')) + sorted(glob.glob(f'{T}/c_a81d905e0877_empty_500_300*.tr'))
        run('ours', ours, False, out)
