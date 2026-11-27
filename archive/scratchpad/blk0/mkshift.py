"""mkshift.py BASE TRAINED FIT_TXT OUT (networks agent 2026-11-23, coordinator 07:35): OUT = TRAINED, with every weight the fit left
bit-identical to BASE (unvisited) shifted by the table's held-out mean value change / 64, read from FIT_TXT (tdtrace's 'before' and last
epoch per-table 'mean value'). So the unvisited weights move with the visited ones and off-path boards are not left at the old level."""
import sys, re, os, numpy as np
base, tr, fit, out = sys.argv[1:5]
before, last, cur = {}, {}, None
for l in open(fit):
    if l.startswith('tdtrace | before'): cur = before
    elif l.startswith('tdtrace | epoch'): cur = last; last.clear()
    m = re.match(r'tdtrace \|\s+table\s+(\d+):\s+(\d+) held-out records.*mean value\s+(-?[\d.]+)', l)
    if m and cur is not None and int(m.group(2)) > 0: cur[int(m.group(1))] = float(m.group(3))
sh = {t: last[t] - before[t] for t in before if t in last}
print("shift per table (board units):", {t: round(v) for t, v in sorted(sh.items())})
TL = 8 << 24; CH = 1 << 24; n = os.path.getsize(base) // 4
a = np.memmap(base, dtype=np.float32, mode='r'); b = np.memmap(tr, dtype=np.float32, mode='r'); d = np.memmap(out, dtype=np.float32, mode='w+', shape=(n,))
cnt = {}
for i in range(0, n, CH):
    t = i // TL; x = np.array(b[i:i+CH]); same = x == a[i:i+CH]
    if t in sh: x[same] += np.float32(sh[t] / 64)
    cnt[t] = cnt.get(t, 0) + int(same.sum()); d[i:i+CH] = x
d.flush(); print("unvisited share per table:", {t: round(c / TL, 4) for t, c in sorted(cnt.items())}); print("written", out)
