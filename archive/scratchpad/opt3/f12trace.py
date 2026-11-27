# data agent 2026-11-25: free12_2048 decisions of real play. In each game of the traces (board, afterstate pairs, games split by a 0
# word) every board to move whose four largest tiles are 16384 8192 4096 2048 (5th under 2048) is a free12 decision. Key = the board
# with tiles of 2048 and above set to 15 (the record's anonymous walls), least of the 8 turns. Stage won: the afterstate of the last
# such board holds two 2048s. args: OUT.npz TRACE...   (writes keys, game ids, per-game won)
# F_TOP=14,13,12 (env) sizes another stage the same way: the walls are those tiles once each, no tile from 2048 up to the smallest wall,
# tiles of the smallest wall and above become 15, and the stage is won when a 2048 appears (4442f_2048).
import numpy as np, sys, os
TOP = [int(x) for x in os.environ.get('F_TOP', '14,13,12,11').split(',')]; LO = min(TOP); NEED = 1 + (11 in TOP)
def fsym(b, k):
    if k & 4:
        a = (b & np.uint64(0xF0F00F0FF0F00F0F)) | ((b & np.uint64(0x0000F0F00000F0F0)) << np.uint64(12)) | ((b & np.uint64(0x0F0F00000F0F0000)) >> np.uint64(12))
        b = (a & np.uint64(0xFF00FF0000FF00FF)) | ((a & np.uint64(0x00FF00FF00000000)) >> np.uint64(24)) | ((a & np.uint64(0x00000000FF00FF00)) << np.uint64(24))
    if k & 1: b = ((b & np.uint64(0xF000F000F000F000)) >> np.uint64(12)) | ((b & np.uint64(0x0F000F000F000F00)) >> np.uint64(4)) | ((b & np.uint64(0x00F000F000F000F0)) << np.uint64(4)) | ((b & np.uint64(0x000F000F000F000F)) << np.uint64(12))
    if k & 2: b = (b >> np.uint64(48)) | ((b >> np.uint64(16)) & np.uint64(0xFFFF0000)) | ((b << np.uint64(16)) & np.uint64(0xFFFF00000000)) | (b << np.uint64(48))
    return b
def nib(d, i): return ((d >> np.uint64(4 * i)) & np.uint64(15)).astype(np.int8)
keys = []; gids = []; won = []; gid = 0; ngames = 0; entries = []
for f in sys.argv[2:]:
    d = np.fromfile(f, dtype='<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z + 1]; en = np.r_[z, len(d)]
    # free12 test on every word (cheap enough per file)
    cnt = np.zeros((len(d), len(TOP)), np.int8); ge = np.zeros(len(d), np.int8); m = d.copy(); c11 = np.zeros(len(d), np.int8)
    for i in range(16):
        e = nib(d, i)
        for j, v in enumerate(TOP): cnt[:, j] += (e == v)
        ge += (e >= 11); c11 += (e == 11); m |= np.where(e >= LO, np.uint64(15) << np.uint64(4 * i), np.uint64(0))
        del e
    ok = (ge == len(TOP)) & (cnt == 1).all(axis=1)
    for a, b in zip(st, en):
        if b - a < 2: continue
        ngames += 1; idx = a + 2 * np.flatnonzero(ok[a:b:2])
        if len(idx) == 0: continue
        keys.append(m[idx]); gids.append(np.full(len(idx), gid, np.int32)); entries.append(d[idx[0]])
        last = idx[-1] + 1; won.append(bool(last < b and c11[last] >= NEED)); gid += 1
    del d, cnt, ge, m, ok
x = np.concatenate(keys); c = x.copy()
for k in range(1, 8): c = np.minimum(c, fsym(x, k))
g = np.concatenate(gids); w = np.array(won)
np.savez(sys.argv[1], keys=c, gid=g, won=w, entry=np.array(entries, dtype='<u8'))
print(f'{ngames} games, {gid} with stage decisions (walls {TOP}), stage won {w.mean():.4f}; {len(c)} decisions ({len(c)/max(gid,1):.0f} a game), {len(np.unique(c))} distinct keys')
