#!/usr/bin/env python3
"""runs/mxprofile.py LOG...: where the games of macroxue's published runs end. The logs (outputs/2048b.dN of the
repository, 1000 games per depth) give for every game the last board, the score, the largest tile and the tile sum.
Per log: the share of the games that reach the 16384, and among those the share that end in each band of the tile
sum before a 32768 is made (the bands of our own table, journal 2026-11-12 12:02)."""
import sys, re
BANDS = [(16384, 23552, 'below 23552'), (23552, 25600, '23552-25599 (24576)'), (25600, 27648, '25600-27647'), (27648, 29696, '27648-29695 (28672)'),
         (29696, 31744, '29696-31743 (30720)'), (31744, 32768, '31744-32767'), (32768, 1 << 30, '32768 and more, no tile')]
ours = [1.10, 1.71, 0.54, 1.71, 3.59, 11.89, 6.91]   # x13best with the 55 frames; f94 with them is within 0.3 on every band
cols = []
for f in sys.argv[1:]:
    g = [(int(m.group(1)), int(m.group(2)), int(m.group(3))) for m in re.finditer(r'score (\d+) max (\d+) sum (\d+)', open(f).read())]
    n = len(g); r16 = [x for x in g if x[1] >= 16384]; w = [x for x in r16 if x[1] >= 32768]
    d = [x for x in r16 if x[1] < 32768]
    row = [100 * sum(1 for x in d if lo <= x[2] < hi) / len(r16) for lo, hi, _ in BANDS]
    cols.append((f.split('.')[-1], n, 100 * len(r16) / n, 100 * len(w) / n, 100 * len(w) / len(r16), row, sorted(x[2] for x in d)))
print('%-28s' % 'log' + ''.join('%9s' % c[0] for c in cols) + '     ours')
print('%-28s' % 'games' + ''.join('%9d' % c[1] for c in cols))
print('%-28s' % 'reach the 16384' + ''.join('%8.1f%%' % c[2] for c in cols))
print('%-28s' % '32768 of all games' + ''.join('%8.1f%%' % c[3] for c in cols))
print('%-28s' % '32768 of those with 16384' + ''.join('%8.1f%%' % c[4] for c in cols) + '   72.9%')
print('lost, as a share of the games that reach the 16384, by tile sum of the last board:')
for i, (_, _, name) in enumerate(BANDS): print('  %-26s' % name + ''.join('%8.2f%%' % c[5][i] for c in cols) + '  %6.2f%%' % ours[i])
print('  %-26s' % 'all' + ''.join('%8.2f%%' % sum(c[5]) for c in cols) + '  %6.2f%%' % sum(ours))
if len(cols) == 1:
    import collections
    h = collections.Counter((s // 256) * 256 for s in cols[0][6])
    for k in sorted(h): print('   %5d-%5d %3d %s' % (k, k + 255, h[k], '#' * h[k]))
