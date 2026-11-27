#!/usr/bin/env python3
# topsamp.py OUT SUMMARY TAG: once a second, the top 5 processes by CPU over the last second (pid, name, % of one CPU, CPUs it ran on) and each CPU's MHz; at SIGTERM, a summary line
import os, sys, time, signal, subprocess
out, summ, tag = sys.argv[1], sys.argv[2], sys.argv[3]
HZ = os.sysconf('SC_CLK_TCK'); me = os.getpid()
def snap():
    d = {}
    for p in os.listdir('/proc'):
        if not p.isdigit(): continue
        try:
            s = open(f'/proc/{p}/stat').read(); r = s.rfind(')'); f = s[r+2:].split()
            d[int(p)] = (s[s.find('(')+1:r], int(f[11]) + int(f[12]), int(f[36]))
        except Exception: pass
    return d
def mhz(): return [int(float(l.split(':')[1])) for l in open('/proc/cpuinfo') if l.startswith('cpu MHz')]
tot = {}; names = {}; mz = []; stop = [False]
signal.signal(signal.SIGTERM, lambda *a: stop.__setitem__(0, True))
gp = subprocess.Popen(['nvidia-smi', '--query-gpu=pstate,clocks.sm,clocks.mem,utilization.gpu,power.draw,clocks_event_reasons.active', '--format=csv,noheader,nounits', '-lms', '1000'], stdout=subprocess.PIPE, text=True, bufsize=1)
os.set_blocking(gp.stdout.fileno(), False); gl = ['']; gpus = []
def gread():
    try:
        while True:
            l = gp.stdout.readline()
            if not l: break
            gl[0] = l.strip().replace(', ', ' ')
    except Exception: pass
prev = snap(); t0 = time.time(); fo = open(out, 'w')
while not stop[0]:
    time.sleep(1)
    cur = snap(); dt = time.time() - t0; t0 = time.time(); rows = []
    for p, (n, t, c) in cur.items():
        if p == me or p not in prev: continue
        dd = t - prev[p][1]
        if dd > 0: rows.append((dd / HZ / dt * 100, p, n, c)); tot[p] = tot.get(p, 0) + dd / HZ; names[p] = n
    rows.sort(reverse=True); m = mhz(); mz.append(m)
    gread(); gpus.append(gl[0]); fo.write(time.strftime('%H:%M:%S') + ' | ' + ', '.join(f'{p} {n} {u:.0f}% cpu{c}' for u, p, n, c in rows[:5]) + ' | MHz ' + ' '.join(map(str, m)) + ' | GPU (pstate, SM MHz, mem MHz, util %, W, reasons) ' + gl[0] + '\n'); fo.flush()
    prev = cur
# CPUs a process ran on are sampled once a second (the last CPU), so the line names the busiest processes and where they were seen
gp.terminate()
from collections import Counter
ps = Counter(g.split(' ')[0] for g in gpus if g)
sm = [int(g.split(' ')[1]) for g in gpus if g and g.split(' ')[1].isdigit()]
top = sorted(tot.items(), key=lambda x: -x[1])[:8]
lo = [min(c) for c in zip(*mz)] if mz else []; av = [sum(c) // len(c) for c in zip(*mz)] if mz else []
open(summ, 'a').write(f"{tag}: CPU seconds by process during the run: " + ', '.join(f'{p} {names[p]} {s:.0f}' for p, s in top) + f" | MHz per CPU, mean {' '.join(map(str, av))}; lowest {' '.join(map(str, lo))} | GPU pstates {dict(ps)}, SM MHz mean {sum(sm) // max(1, len(sm))} lowest {min(sm) if sm else 0}\n")
