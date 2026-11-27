# data agent 2026-11-27 03:30: real squeeze entries (coordinator 03:25). From a srclog (game, move, board, afterstate, code, table): in each
# game that enters the window after 31744 (walls 16384 8192 4096 and one 2048), the first board of tile sum 32640 or more. Writes
# entries.bin (u64 boards, in game order), entries.txt (game, board, tile sum, outcome: 1 when a later afterstate holds a second 2048,
# the chooser of the entry move, the number of window moves from the entry to the end) and moves.npz (per entry the (code, table) of every
# move from the entry to the end, for the comparison with the optimal line).
import sys, numpy as np
f, out = sys.argv[1], sys.argv[2]
def ts(b): return sum(1 << n for n in ((b >> (4 * i)) & 15 for i in range(16)) if n)
def cnt(b, v): return sum(((b >> (4 * i)) & 15) == v for i in range(16))
inw, done, ent, seqs = set(), set(), {}, {}
for l in open(f):
    p = l.split(); g = int(p[0])
    if g in done: continue
    b = int(p[2], 16); s = ts(b)
    if g not in inw:
        if s < 31744 or not all(cnt(b, v) >= 1 for v in (14, 13, 12)) or cnt(b, 11) != 1: continue
        inw.add(g)
    if g not in ent and s >= 32640: ent[g] = (b, s); seqs[g] = []
    a = int(p[3], 16)
    if g in ent: seqs[g].append((int(p[2], 16), int(p[4]), int(p[5])))
    if cnt(a, 11) >= 2: done.add(g)
gs = sorted(ent); won = [int(g in done) for g in gs]
np.array([ent[g][0] for g in gs], dtype=np.uint64).tofile(f'{out}/entries.bin')
ch = lambda c, t: 'u8m_CD' if t == 1 and 1 <= c <= 3 else 'sq8y' if t == 0 and 1 <= c <= 3 else {0: 'search', 5: 'frame', 6: 'envelope', 12: 'ENVUM'}.get(c, f'c{c}t{t}')
with open(f'{out}/entries.txt', 'w') as o:
    for g, w in zip(gs, won): b, s = ent[g]; o.write(f'{g} {b:016x} {s} {w} {ch(*seqs[g][0][1:])} {len(seqs[g])}\n')
np.savez(f'{out}/moves.npz', **{str(g): np.array(seqs[g], dtype=np.uint64) for g in gs})
print(f'{len(inw)} games in the window, {len(ent)} reach 32640, {sum(won)} of them make the second 2048 ({np.mean(won):.4f}); entry sums {min(x[1] for x in ent.values())} to {max(x[1] for x in ent.values())}')
import collections; print('entry sums:', dict(collections.Counter(x[1] for x in ent.values()).most_common(8))); print('chooser at the entry:', dict(collections.Counter(ch(*seqs[g][0][1:]) for g in gs)))
