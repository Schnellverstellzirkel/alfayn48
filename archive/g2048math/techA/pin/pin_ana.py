# which layer pins the 1024 (tech A 2026-11-24, Lean 9.91): srclog lines "game move board after layer table"; boards to move with tile
# sum 31744..32767 holding a 16384 and one 1024. For each layer and table: boards, boards where a legal move moves the 1024 without
# merging it, boards where the chosen move does.
import sys, collections
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30')
from pocketlib import moves
def cl(x): return [(x >> (4 * i)) & 15 for i in range(16)]
LAY = {0: 'search', 1: 'table forced', 2: 'table changed', 3: 'table kept', 4: 'relabelled', 5: 'frame', 6: 'envelope', 7: 'other'}
R = collections.defaultdict(lambda: [0, 0, 0])
for l in open(sys.argv[1]):
    p = l.split(); b = cl(int(p[2], 16)); a = cl(int(p[3], 16)); lay = int(p[4]); tb = int(p[5])
    s = sum(1 << v for v in b if v)
    if not (31744 <= s < 32768 and 14 in b and b.count(10) == 1): continue
    i10 = b.index(10)
    def moved(x): return x.count(10) == 1 and x.index(10) != i10
    big = [i for i in range(16) if b[i] >= 11]
    def alone(x): return moved(x) and all(x[i] == b[i] for i in big)
    ms = moves(b); can = any(alone(m) for m in ms); did = alone(a)
    for k in (('all',), ('layer', LAY.get(lay, lay)), ('layer', LAY.get(lay, lay), 'table', tb)):
        r = R[k]; r[0] += 1; r[1] += can; r[2] += did
for k in sorted(R, key=str):
    n, c, d = R[k]; print(k, n, 'can move 1024 alone (no tile of 2048+ moves) %.1f%%' % (100 * c / n), 'moved %.2f%%' % (100 * d / n), 'moved when possible %.2f%%' % (100 * d / max(c, 1)))
