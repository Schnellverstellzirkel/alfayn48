# data agent 2026-11-25: D2 coverage of the uni6x stand-in from architecture's live logs (G2048_U6LOG, 16-byte records). Decisions
# where uni6x gave the move (table 3), keyed by the canonical real board (least of the 8 turns, as the mask stores). Games split in two
# halves by chunk and game number; held-out coverage of the second half's decisions by the boards of the first 1/16 .. all of the first.
import sys, glob, numpy as np
dt = np.dtype([('b', '<u8'), ('m', 'u1'), ('d', 'u1'), ('c', 'u1'), ('t', 'u1'), ('g', '<u4')])
dirs = sorted(d for d in glob.glob('/mnt/steamlibrary/g2048math/u6log/rec/*') if not d.endswith('.part'))
def canon(b):
    out = b.copy()
    def fs(x, k):
        if k & 4:
            a = (x & np.uint64(0xF0F00F0FF0F00F0F)) | ((x & np.uint64(0x0000F0F00000F0F0)) << np.uint64(12)) | ((x & np.uint64(0x0F0F00000F0F0000)) >> np.uint64(12))
            x = (a & np.uint64(0xFF00FF0000FF00FF)) | ((a & np.uint64(0x00FF00FF00000000)) >> np.uint64(24)) | ((a & np.uint64(0x00000000FF00FF00)) << np.uint64(24))
        if k & 1: x = ((x & np.uint64(0xF000F000F000F000)) >> np.uint64(12)) | ((x & np.uint64(0x0F000F000F000F00)) >> np.uint64(4)) | ((x & np.uint64(0x00F000F000F000F0)) << np.uint64(4)) | ((x & np.uint64(0x000F000F000F000F)) << np.uint64(12))
        if k & 2: x = (x >> np.uint64(48)) | ((x >> np.uint64(16)) & np.uint64(0xFFFF0000)) | ((x << np.uint64(16)) & np.uint64(0xFFFF00000000)) | (x << np.uint64(48))
        return x
    for k in range(1, 8): out = np.minimum(out, fs(b, k))
    return out
G = []
for i, d in enumerate(dirs):
    fs_ = sorted(glob.glob(d + '/u6_*.bin'))
    if not fs_: continue
    R = np.concatenate([np.fromfile(f, dt) for f in fs_]); R = R[R['t'] == 3]
    k = canon(R['b'])
    for g in np.unique(R['g']): G.append(k[R['g'] == g])
n = len(G); print(len(dirs), 'chunks,', n, 'games,', sum(len(x) for x in G), 'uni6x decisions,', round(sum(len(x) for x in G) / max(n, 1)), 'a game')
A = G[0::2]; B = np.concatenate(G[1::2]) if n > 1 else np.zeros(0, np.uint64)
for frac in [16, 8, 4, 2, 1]:
    m = max(1, len(A) // frac); S_ = np.unique(np.concatenate(A[:m])); print(f'  {m} games: {len(S_)} distinct boards, held-out coverage {np.isin(B, S_).mean():.4f}')
