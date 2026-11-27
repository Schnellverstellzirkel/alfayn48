# data agent 2026-11-25 22:55: labelled arrivals at the free12 stop. In each game of the traces (board, afterstate pairs, games split by
# a 0 word), the first board to move with the walls 16384 8192 4096 2048 once each (5th under 2048) and tile sum >= STOP (31744). Labels:
# real win (a 32768 appears later in the game) and the free12 proxy (the afterstate of the game's last free12 board holds two 2048s).
# args: OUT.npz TRACE...   writes board, real, proxy, entry (the game's first free12 board), reached (bool per free12 game)
import numpy as np, sys
STOP = 31744
def nib(d, i): return ((d >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int64)
arr = []; real = []; prox = []; ent = []; reached = []; ng = 0; nreal_all = []
for f in sys.argv[2:]:
    d = np.fromfile(f, dtype='<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z + 1]; en = np.r_[z, len(d)]
    cnt = np.zeros((len(d), 4), np.int8); ge = np.zeros(len(d), np.int8); c11 = np.zeros(len(d), np.int8); has15 = np.zeros(len(d), bool); ts = np.zeros(len(d), np.int64)
    for i in range(16):
        e = nib(d, i)
        for j, v in enumerate([14, 13, 12, 11]): cnt[:, j] += (e == v)
        ge += (e >= 11); c11 += (e == 11); has15 |= (e == 15); ts += np.where(e > 0, np.left_shift(1, e), 0)
    ok = (ge == 4) & (cnt == 1).all(axis=1)
    for a, b in zip(st, en):
        if b - a < 2: continue
        ng += 1; idx = a + 2 * np.flatnonzero(ok[a:b:2])
        if len(idx) == 0: continue
        rw = bool(has15[a:b].any()); last = idx[-1] + 1; pw = bool(last < b and c11[last] >= 2)
        ent.append(d[idx[0]]); nreal_all.append(rw); j = idx[ts[idx] >= STOP]
        reached.append(len(j) > 0)
        if len(j): arr.append(d[j[0]]); real.append(rw); prox.append(pw)
    del d, cnt, ge, c11, has15, ts, ok
np.savez(sys.argv[1], board=np.array(arr, dtype='<u8'), real=np.array(real), proxy=np.array(prox), entry=np.array(ent, dtype='<u8'), reached=np.array(reached), real_all=np.array(nreal_all))
r = np.array(real); p = np.array(prox); ra = np.array(nreal_all)
print(f'{ng} games, {len(ent)} free12 games (real win {ra.mean():.4f}), {len(arr)} reach tile sum {STOP} in the stage: real win {r.mean():.4f}, proxy {p.mean():.4f}, agree {(r == p).mean():.4f}')
