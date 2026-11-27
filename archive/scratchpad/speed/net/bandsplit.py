# bandsplit.py: where the UMPLY arms win or lose games against base, from the paired outputs (game i of A against game i of B).
# The death band of a lost game is its tile sum at the end (last column of --out), in bands of 1024.
# For each band: losses of A and of B whose death is in the band; discordant pairs (one lost, one won) by the loser's death band.
import sys, glob, os
N = os.path.dirname(os.path.abspath(__file__))
def rows(f):
    out = []
    for l in open(f):
        x = l.split(); out.append((int(x[0]), int(x[-1]) >> 10, int(x[2])))   # the last column: the tile sum at the end
    return out
def cut(b):   # bands of 1024 grouped
    for lo, hi, name in [(0, 16, '<16k'), (16, 24, '16-24k'), (24, 28, '24-28k'), (28, 30, '28-30k'), (30, 31, '30-31k'), (31, 32, '31-32k'), (32, 33, '32-33k'), (33, 99, '33k+')]:
        if lo <= b < hi: return name
    return '?'
def pairs(pre, arm, extra):
    A, B = [], []
    for fa, fb in extra:
        if os.path.exists(fa) and os.path.exists(fb): A += rows(fa); B += rows(fb)
    for fb in sorted(glob.glob(f'{N}/{pre}_{arm}_*.out')):
        s = fb.rsplit('_', 1)[1]; fa = f'{N}/{pre}_base_{s}'
        if os.path.exists(fa): A += rows(fa); B += rows(fb)
    return A, B
for title, pre, arm, extra in [('28672 pool, K=3', 'upm', 'u3', [(f'{N}/upair_base.out', f'{N}/upair_u3.out')]), ('28672 pool, K=4', 'upm', 'u4', [(f'{N}/upair_base.out', f'{N}/upair_u4.out')]),
                               ('28672 pool, K=2', 'upm', 'u2', []), ('empty board, K=3', 'upe', 'u3', []), ('empty board, K=2', 'upe', 'u2', []),
                               ('empty board, K=2 below 32768', 'upe', 'ub', []), ('28672 pool, K=2 below 32768', 'upm', 'ub', []), ('empty board, K=1 below 32768', 'upe', 'u1b', []), ('empty board, K=2 on 2 allowed', 'upe', 'u2n2', []), ('empty board, K=2 on 3 allowed', 'upe', 'u2n3', [])]:
    A, B = pairs(pre, arm, extra)
    if not A: continue
    n = len(A); names = ['<16k', '16-24k', '24-28k', '28-30k', '30-31k', '31-32k', '32-33k', '33k+']
    la = {k: 0 for k in names}; lb = dict(la); da = dict(la); db = dict(la)
    for (wa, ba, _), (wb, bb, _) in zip(A, B):
        if not wa: la[cut(ba)] = la.get(cut(ba), 0) + 1
        if not wb: lb[cut(bb)] = lb.get(cut(bb), 0) + 1
        if wa and not wb: db[cut(bb)] = db.get(cut(bb), 0) + 1    # B lost a pair that A won, by B's death band
        if wb and not wa: da[cut(ba)] = da.get(cut(ba), 0) + 1    # A lost a pair that B won, by A's death band
    print(f'== {title}: {n} pairs, base won {sum(a[0] for a in A)}, arm won {sum(b[0] for b in B)}')
    print('   band      base losses  arm losses  | discordant: base lost  arm lost  (arm minus base, per 1,000 pairs)')
    for k in names:
        if la[k] or lb[k]: print(f'   {k:>7}   {la[k]:8d}   {lb[k]:9d}   |  {da[k]:9d}  {db[k]:9d}   {1000 * (da[k] - db[k]) / n:+6.1f}')
