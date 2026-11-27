# vectorized frame predicates: CUT (the next chain value exists but not in the snake slot after the chain end) and OFF (max not in a corner)
import numpy as np
SNAKE = np.array([0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12])
def syms():
    P = []
    for t in range(8):
        idx = []
        for r in range(4):
            for c in range(4):
                rr, cc = r, c
                if t & 4: rr, cc = cc, rr
                if t & 1: cc = 3 - cc
                if t & 2: rr = 3 - rr
                idx.append(rr * 4 + cc)
        P.append(idx)
    return np.array(P)
SY = syms()
def frame(B, T=6, full=False):
    """B: (N,16) exponents. Returns dict of arrays: off, L, cut, need, slotv, endv."""
    N = len(B); mx = B.max(1); best = np.full(N, -1, np.int64); arg = np.zeros(N, np.int64)
    for s, P in enumerate(SY):
        O = B[:, P][:, SNAKE]
        dec = (O[:, 1:] > 0) & (O[:, 1:] < O[:, :-1])
        L = 1 + np.cumprod(dec, 1).sum(1)
        decT = (O[:, 1:] >= T) & (O[:, 1:] < O[:, :-1]); LT = 1 + np.cumprod(decT, 1).sum(1)
        key = np.where(O[:, 0] == mx, LT * 1048576 + L * 4096 + O[:, 1].astype(np.int64) * 256 + O[:, 2] * 16 + O[:, 3], -1)
        if full:
            K = np.where((O[:, 0] == mx)[:, None], np.c_[LT, L, O[:, 1:]], -1).astype(np.int64)
            if s == 0: KB = K.copy(); upd = np.ones(N, bool)
            else:
                df = K - KB; nz = df != 0; ix = nz.argmax(1); upd = nz.any(1) & (df[np.arange(N), ix] > 0)
                KB[upd] = K[upd]
            best = np.maximum(best, key); arg[upd] = s
        else:
            upd = key > best; best[upd] = key[upd]; arg[upd] = s
    off = best < 0
    O = B[np.arange(N)[:, None], SY[arg]][:, SNAKE]           # oriented, in snake order
    dec = (O[:, 1:] >= T) & (O[:, 1:] < O[:, :-1])
    L = 1 + np.cumprod(dec, 1).sum(1)
    endv = O[np.arange(N), L - 1]; need = endv - 1
    slotv = np.where(L < 16, O[np.arange(N), np.minimum(L, 15)], -1)
    present = (B == need[:, None]).sum(1) > 0
    cut = (~off) & (L < 16) & present & (slotv != need)
    return dict(off=off, L=L, cut=cut, need=need, slotv=slotv, endv=endv, O=O)
