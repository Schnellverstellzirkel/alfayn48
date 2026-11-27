# whyfeat.py: per picked board, the win rate of the rollouts after the K=2 move minus after the full-depth move (paired, 20 each),
# and the mean of that difference by board features: tile sum band, allowed moves, empty cells, the largest tile kept in a corner or not
import sys, math
N = sys.argv[1]; R = 20
B = [l.split() for l in open(f'{N}/why_boards.txt')]
wf = [int(l.split()[0]) for l in open(f'{N}/why_r_full.out')]; wk = [int(l.split()[0]) for l in open(f'{N}/why_r_k2.out')]
cells = lambda x: [(x >> (4 * i)) & 15 for i in range(16)]
empt = lambda x: sum(1 for c in cells(x) if c == 0)
def corner(x): c = cells(x); m = max(c); return any(c[i] == m for i in (0, 3, 12, 15))
rows = []
for i, x in enumerate(B):
    b, s, una, a0, a1 = int(x[2], 16), int(x[3]), int(x[4]), int(x[9], 16), int(x[10], 16)
    d = (sum(wk[i * R:(i + 1) * R]) - sum(wf[i * R:(i + 1) * R])) / R
    rows.append(dict(d=d, band='%d-%dk' % ((s >> 11) * 2, (s >> 11) * 2 + 2), una=una, empty=min(empt(b), 6), cf=corner(a0), ck=corner(a1),
                     de=empt(a1) - empt(a0), gf=float(x[7]), gk=float(x[8]), wf=sum(wf[i * R:(i + 1) * R]) / R))
def show(title, key):
    g = {}
    for r in rows: g.setdefault(key(r), []).append(r['d'])
    print(title)
    for k in sorted(g, key=str):
        v = g[k]; m = sum(v) / len(v); sd = math.sqrt(sum((y - m) ** 2 for y in v) / max(1, len(v) - 1)) / math.sqrt(len(v))
        print(f'   {str(k):>22}: {len(v):4d} boards, K=2 minus full {100 * m:+6.1f} +- {100 * sd:4.1f} points')
show('all boards', lambda r: 'all')
show('by tile sum', lambda r: r['band'])
show('by allowed legal moves', lambda r: r['una'])
show('by empty cells on the board (6 = 6 or more)', lambda r: r['empty'])
show('largest tile in a corner after the move (full, K=2)', lambda r: f"full {'in' if r['cf'] else 'out'}, K=2 {'in' if r['ck'] else 'out'}")
show('empty cells after the K=2 move minus after the full move', lambda r: max(-2, min(2, r['de'])))
show('win rate after the full move (where the boards stand)', lambda r: f"{int(r['wf'] * 4) / 4:.2f}")
