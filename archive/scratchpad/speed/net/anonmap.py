# anonmap.py PID: the anonymous regions of a process grouped by size, and its file mappings over 50 MB resident
import sys, re
from collections import defaultdict
p = sys.argv[1]; regs = []; cur = None
for l in open(f'/proc/{p}/smaps'):
    m = re.match(r'^([0-9a-f]+)-([0-9a-f]+) \S+ \S+ \S+ \S+\s*(.*)$', l)
    if m: cur = [(int(m.group(2), 16) - int(m.group(1), 16)) / 2**20, m.group(3).strip() or '[anon]', 0.0]; regs.append(cur); continue
    if l.startswith('Rss:') and cur: cur[2] = int(l.split()[1]) / 1024
b = defaultdict(lambda: [0, 0.0, 0.0])
for sz, n, rss in regs:
    if n == '[anon]': k = '64 MB arena' if 63 < sz <= 64.1 else ('2 MB stack' if 1.99 < sz < 2.02 else ('under 1 MB' if sz < 1 else f'{sz:.0f} MB anon'))
    else: k = n if rss > 50 else 'other files'
    b[k][0] += 1; b[k][1] += sz; b[k][2] += rss
for k, v in sorted(b.items(), key=lambda x: -x[1][2])[:14]: print(f'{k[-60:]:>60}: {v[0]:4d} regions, {v[1]:8.0f} MB mapped, {v[2]:7.0f} MB resident')
