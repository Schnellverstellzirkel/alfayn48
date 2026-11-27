# techniques agent D: merges of big tiles (2^10 and up) on every move of the trace, with the formation before and after.
# m_e (merges that create 2^e in the move b_t -> x_t) from tile counts: count_x[e] = count_b[e] + m_e - 2 m_(e+1).
# Out: npz of events: board index (into the label arrays), exponent created, number of big merges in the move.
import sys, numpy as np
d = np.fromfile(sys.argv[1], dtype='<u8'); z = np.flatnonzero(d == 0)
starts = np.concatenate(([0], z[:-1] + 1))
bi, xi = [], []
for s, e in zip(starts, z):
    k = (e - s - 1) // 2  # moves
    bi.append(s + 2 * np.arange(k)); xi.append(s + 2 * np.arange(k) + 1)
lens = np.array([(e - s + 1) // 2 for s, e in zip(starts, z)])  # boards to move per game incl. the last
off = np.concatenate(([0], np.cumsum(lens)[:-1]))
gidx = np.concatenate([off[g] + np.arange(len(bi[g])) for g in range(len(bi))])  # label index of b_t
bi = np.concatenate(bi); xi = np.concatenate(xi)
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
ev_i, ev_e, ev_n = [], [], []
CH = 1 << 18
for a in range(0, len(bi), CH):
    b = d[bi[a:a + CH]]; x = d[xi[a:a + CH]]
    cb = ((b[:, None] >> sh) & np.uint64(15)).astype(np.int8); cx = ((x[:, None] >> sh) & np.uint64(15)).astype(np.int8)
    nb = np.stack([(cb == e).sum(1) for e in range(16)], 1).astype(np.int16)
    nx = np.stack([(cx == e).sum(1) for e in range(16)], 1).astype(np.int16)
    m = np.zeros((len(b), 17), np.int16)
    for e in range(15, 0, -1): m[:, e] = nx[:, e] - nb[:, e] + 2 * m[:, e + 1]
    big = m[:, 10:16]
    for j in np.flatnonzero(big.sum(1) > 0):
        es = [10 + k for k in range(6) for _ in range(big[j, k])]
        ev_i.append(gidx[a + j]); ev_e.append(max(es)); ev_n.append(len(es))
np.savez(sys.argv[2], i=np.array(ev_i), e=np.array(ev_e, np.int8), n=np.array(ev_n, np.int8))
print(len(ev_i), "moves with a merge of 1024 or more")
