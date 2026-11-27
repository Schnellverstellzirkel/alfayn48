#!/usr/bin/env python3
"""union_rate.py (scheduling agent, 2026-11-24 20:50): the union's progress rate per window, beside the number of CPU guests
(--low and fast-lane jobs) and card clients on the union's second threads in that window. For the coordinator's question:
what the second-thread jobs cost the critical path. Reads the union's progress file and runs/q/daemon.log.
Usage: union_rate.py [WINDOW_MIN]"""
import re, sys, time, datetime
S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
PROG = S + '/sq/union32848.txt'; LOG = '/home/amipo/workspace/Glass-of-water/g2048/runs/q/daemon.log'
T0 = time.mktime((2026, 11, 24, 18, 29, 36, 0, 0, -1)); W = float(sys.argv[1]) * 60 if len(sys.argv) > 1 else 1200.0
SECOND = {1, 3, 5, 7, 13, 15}   # the second threads of cores 0 to 3, 6 and 7 (the union runs one thread per core)
pts = [(T0 + int(t), float(p), int(t), int(s)) for s, p, t in re.findall(r'tile sum (\d+), ([\d.]+)% of the states, (\d+) s', open(PROG).read())]
# intervals of guests on the union's second threads, from start and end lines
run = {}; iv = []
for line in open(LOG):
    if not line.startswith('11-24 '): continue
    m = re.match(r'11-24 (\d\d:\d\d:\d\d) (start|end|requeue) (\S+?):?\s', line)
    if not m: continue
    t = time.mktime(time.strptime('2026-11-24 ' + m.group(1), '%Y-%m-%d %H:%M:%S')); name = m.group(3)
    if m.group(2) == 'start':
        c = re.search(r'cpus \[([\d, ]*)\]', line); g = re.search(r'gpu (\d+) MiB', line)
        cp = {int(v) for v in c.group(1).split(',') if v.strip()} if c else set()
        if name.startswith('math_1124_162718'): continue
        if cp & SECOND or cp & {0, 2, 4, 6, 12, 14}: run[name] = (t, cp, int(g.group(1)) > 0 if g else False)
    elif name in run:
        t1, cp, card = run.pop(name); iv.append((t1, t, cp, card))
now = time.time()
for name, (t1, cp, card) in run.items(): iv.append((t1, now, cp, card))
def guests(a, b, card):
    """thread-seconds per second on the union's cores in [a, b] by CPU guests (card False) or card clients (card True)"""
    tot = 0.0
    for t1, t2, cp, cd in iv:
        if cd != card: continue
        o = max(0.0, min(b, t2) - max(a, t1)); tot += o * len(cp & (SECOND | {0, 2, 4, 6, 12, 14}))
    return tot / max(1.0, b - a)
print(f"union rate per {W / 60:.0f} min window (% of the states a second), and the threads its cores share (mean count)")
print(f"{'window':13s} {'tile sum':>8s} {'rate':>9s} {'CPU guests':>10s} {'card':>5s}")
a = pts[0][0]; i0 = 0
while True:
    b = a + W
    js = [k for k, p in enumerate(pts) if a <= p[0] <= b]
    if not js: break
    j0, j1 = js[0], js[-1]
    if j1 > j0:
        r = (pts[j1][1] - pts[j0][1]) / (pts[j1][2] - pts[j0][2])
        print(f"{time.strftime('%H:%M', time.localtime(pts[j0][0]))}-{time.strftime('%H:%M', time.localtime(pts[j1][0]))} {pts[j1][3]:>8d} {r:9.6f} {guests(pts[j0][0], pts[j1][0], False):10.2f} {guests(pts[j0][0], pts[j1][0], True):5.2f}")
    a = b
