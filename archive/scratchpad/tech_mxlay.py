# techniques agent: layouts of macroxue's last boards (outputs/2048b.dN), analysis only
import sys, re, collections, math
def parse(fn):
    rows, out = [], []
    for l in open(fn):
        if l.startswith('|'):
            rows.append([int(x) if x.strip() else 0 for x in re.sub(r'[<>]', ' ', l).strip().strip('|').split('|')])
        elif l.startswith('score') and len(rows) >= 4:
            c = [v for r in rows[-4:] for v in r]; out.append((c, int(l.split()[1]), int(l.split()[5]))); rows = []
    return out
def lay(c):
    # orient: largest tile to cell 0 by the 8 symmetries
    def sym(c, k):
        g = [c[4*r:4*r+4] for r in range(4)]
        for _ in range(k % 4): g = [list(x) for x in zip(*g[::-1])]
        if k >= 4: g = [r[::-1] for r in g]
        return [v for r in g for v in r]
    best = None
    for k in range(8):
        s = sym(c, k)
        if s[0] == max(c):
            key = (s[1] + s[4] * 0, s)  # prefer the second tile in row 0
            if best is None or s[1] > best[1]: best = s
    if best is None: return 'max not in corner', c
    s = best
    order = sorted(range(16), key=lambda i: -s[i])
    top4 = set(order[:4]); top2 = set(order[:2])
    if top4 == {0, 1, 2, 3}: t = 'row of 4'
    elif top4 == {0, 1, 4, 5}: t = '2x2 block'
    elif top4 <= {0, 1, 2, 4, 5, 6}: t = '3x2 other'
    else: t = 'other'
    return t, s
if __name__ == '__main__':
    for fn in sys.argv[1:]:
        g = parse(fn); C = collections.Counter(); D = collections.Counter(); ex = {}
        for c, sc, sm in g:
            t, s = lay(c); won = max(c) >= 32768
            C[(won, t)] += 1
            if not won and sm >= 16384: D[t] += 1; ex.setdefault(t, s)
        print(fn.split('/')[-1], len(g), 'games')
        for (won, t), v in sorted(C.items()): print(f"  {'past 32768' if won else 'died before'}: {t}: {v}")
        for t, s in ex.items(): print('  example death', t, [s[4*r:4*r+4] for r in range(4)])
