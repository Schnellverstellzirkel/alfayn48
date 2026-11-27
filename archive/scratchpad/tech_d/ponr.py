# techniques agent D, 2026-11-20: the 13 games whose 1024 build starts with the 16384 off its corner. For each, the move where the 16384 last
# left its corner during the 2048 build, and the point of no return before it: the last board with 3 or more empty cells (after it the
# board stays at 2 or fewer until the forced exit). Out: ponr_boards.txt, one line per board: game, move index t, offset from the point of
# no return (0 = that board), tag, empty cells, move played (L R U D), board (16 hex digits, raw frame, cell i at bits 4i).
import sys, numpy as np
sys.path.insert(0, sys.path[0]); import showb
from bsteps_moves import mv
L = dict(np.load('steps.npz')); cor = np.load('cor16.npy')
d, st = showb.d, showb.st
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
B1 = np.flatnonzero((L['step'] == 1) & (L['tin'] == 0) & ~cor)
out = open('ponr_boards.txt', 'w'); out.write("# game t offset tag empty move board | tags: pre = the 50 boards before, ponr = point of no return, fill = after it, exit = board where the 16384 leaves its corner\n")
for r in B1:
    g = L['g'][r]; ia = np.flatnonzero((L['g'] == g) & (L['step'] == 0))
    off = ~cor[ia]; inc = np.flatnonzero(~off)
    k = inc[-1]  # last board of the 2048 build with the 16384 in its corner; the move from it takes the 16384 out
    texit = L['t'][ia[k]]
    # empty cells over the game's boards before the exit
    E = [cells(int(d[st[g] + 2 * t])).count(0) for t in range(texit + 1)]
    q = [t for t in range(texit + 1) if E[t] >= 3]; tp = q[-1]
    print(f"game {g}: died in the 1024 build {L['died'][r]}, won {L['won'][r]}, exit at move {texit} (sum {L['sum'][ia[k]]}, empty {E[texit]}), point of no return at move {tp} ({texit - tp} moves before the exit, sum {showb_sum if False else sum(1 << v for v in cells(int(d[st[g] + 2 * tp])) if v)})")
    for t in range(max(0, tp - 50), texit + 1):
        b = int(d[st[g] + 2 * t]); x = int(d[st[g] + 2 * t + 1]); c = cells(b)
        m = ''.join('LRUD'[dd] for dd in range(4) if mv(c, dd) == cells(x))[:1] or '?'
        tag = 'pre' if t < tp else 'ponr' if t == tp else 'exit' if t == texit else 'fill'
        out.write(f"{g} {t} {t - tp} {tag} {E[t]} {m} {b:016x}\n")
out.close()
