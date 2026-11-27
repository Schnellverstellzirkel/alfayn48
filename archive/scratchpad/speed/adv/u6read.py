# architecture agent 2026-11-25: u6read.py DIR [TRACE]: summary of the G2048_U6LOG records in DIR/u6_*.bin (16 bytes each:
# u64 board, u8 mask, u8 move, u8 source, u8 table, u32 game); with TRACE (--trace --tracex of the same run, first 0) every
# record is checked against the game's boards: its board is the next one in order and its move gives the traced afterstate
import sys, glob, collections, numpy as np
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv'); from trmv import mv
dt = np.dtype([('b', '<u8'), ('m', 'u1'), ('d', 'u1'), ('c', 'u1'), ('t', 'u1'), ('g', '<u4')])
fs = sorted(glob.glob(sys.argv[1] + '/u6_*.bin')); R = np.concatenate([np.fromfile(f, dt) for f in fs]) if fs else np.zeros(0, dt)
def tsum(b): return sum(1 << ((int(b) >> (4 * i)) & 15) for i in range(16) if (int(b) >> (4 * i)) & 15)
m = R['m']; d = R['d']; ins = (d < 4) & ((m >> np.minimum(d, 3)) & 1 == 1)
print(f"{len(fs)} files, {len(R)} records, {len(np.unique(R['g']))} games, {len(R) / max(1, len(np.unique(R['g']))):.0f} records a game")
print(f"mask 0 (in range, no entry): {(m == 0).sum()}; with a mask: {(m > 0).sum()}, the move in the set: {ins.sum()} ({100 * ins.sum() / max(1, (m > 0).sum()):.2f}%)")
print("source codes:", dict(sorted(collections.Counter(R['c'].tolist()).items())), "| tables:", dict(sorted(collections.Counter(R['t'].tolist()).items())))
if len(R): s = [tsum(b) for b in R['b'][:: max(1, len(R) // 20000)]]; print(f"tile sums {min(s)} to {max(s)} (sampled)")
if len(sys.argv) > 2:
    w = np.fromfile(sys.argv[2], '<u8'); G = []; cur = []
    for x in w.tolist():
        if x == 0: G.append(cur); cur = []
        else: cur.append(x)
    bad = 0; pos = collections.defaultdict(int)
    for r in R:
        g = int(r['g']); tg = G[g]; i = pos[g]
        while i + 1 < len(tg) and tg[i] != int(r['b']): i += 2
        if i + 1 >= len(tg) or int(r['d']) > 3 or mv(int(r['b']), int(r['d'])) != tg[i + 1]: bad += 1
        pos[g] = i + 2
    print(f"trace check: {len(R) - bad} of {len(R)} records match the traced board and afterstate")
