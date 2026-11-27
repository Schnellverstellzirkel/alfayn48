#!/usr/bin/env python3
"""runs/bandcmp.py FILE...: deaths by band of the tile sum of the last board, as a share of the games, for game
files of luck that start from the first 16384 (or from an empty board: then only the games that reach a tile sum of
16384 count, and the share that does is printed). Last column: macroxue's depth 8 log (987 games with a 16384).
The bands are the stretches of the four large crossings and what lies between them."""
import sys, re, numpy as np
EDG = [16384, 22528, 24704, 26624, 28800, 30848, 31872, 32256, 32512, 32640, 32704, 32736, 32768, 1 << 30]
NAM = ['16384-22528', '22528-24704 (crossing 24576)', '24704-26624', '26624-28800 (crossing 28672)', '28800-30848 (crossing 30720)', '30848-31872 (crossing 31744)', '31872-32256', '32256-32512', '32512-32640', '32640-32704', '32704-32736', '32736-32768', '32768 and more, no tile']
def mx():
    f = '/mnt/steamlibrary/g2048math/ext/macroxue-2048-ai/outputs/2048b.d8'
    g = [(int(m.group(2)), int(m.group(3))) for m in re.finditer(r'score (\d+) max (\d+) sum (\d+)', open(f).read())]
    r = [x for x in g if x[0] >= 16384]; d = np.array([x[1] for x in r if x[0] < 32768])
    return len(r), d, 100 * sum(1 for x in r if x[0] >= 32768) / len(r)
cols = []
for f in sys.argv[1:]:
    D = np.loadtxt(f, ndmin=2); win = D[:, 0] > 0; ts = D[:, -1]
    ok = win | (ts >= 16384); n = ok.sum(); d = ts[ok & ~win]
    cols.append((f.split('/')[-1].replace('luck_', '').replace('.txt', '')[:22], n, d, 100 * win.sum() / n, 100 * n / len(D)))
n, d, wr = mx(); cols.append(('macroxue d8', n, d, wr, 98.7))
print('%-32s' % 'band' + ''.join('%24s' % c[0] for c in cols))
print('%-32s' % 'games with a 16384' + ''.join('%24d' % c[1] for c in cols))
for i, nm in enumerate(NAM):
    print('%-32s' % nm + ''.join('%23.2f%%' % (100 * ((c[2] >= EDG[i]) & (c[2] < EDG[i + 1])).sum() / c[1]) for c in cols))
print('%-32s' % '32768 of those with a 16384' + ''.join('%23.2f%%' % c[3] for c in cols))
