#!/usr/bin/env python3
"""runs/sched/d8pair.py A_NAME B_NAME [ALONE_S] [PAIR_S] (scheduling agent, 2026-11-21)
Slowdown of two d8 games on the two threads of one core, measured on two running d8 fillers. No game is lost.
Phase 1: both jobs as they are (each on its own core, its second thread idle) for ALONE_S seconds.
Phase 2: A on the first thread of its core and B on the second thread of A's core for PAIR_S seconds. B keeps its own
core in the planner's books, so that core idles and the revert is exact.
Then both go back to their own cpus. Rates are trace bytes per second / 16.2 bytes per move (the traces of 2026-11-21).
"""
import sys, os, json, time, subprocess, importlib.machinery
ROOT = '/home/amipo/workspace/Glass-of-water/g2048'
q = importlib.machinery.SourceFileLoader('q', ROOT + '/runs/q.py').load_module()
RUN = '/mnt/steamlibrary/g2048math/macroxue/run'
A, B = sys.argv[1], sys.argv[2]
ALONE, PAIR = float(sys.argv[3]) if len(sys.argv) > 3 else 600, float(sys.argv[4]) if len(sys.argv) > 4 else 1200
BPM = 16.2


def job(name): return next(x for x in q.load() if x['name'] == name and x['state'] == 'running')
def trace(name):
    tag = job(name)['cmd'][-2]   # play.sh DEPTH SEED GAMES TAG RSS
    return f"{RUN}/mx_d8_{tag}.bin"
def size(p): return os.path.getsize(p)
def pin(name, cpus):
    x = job(name)
    for p in q.job_pids(x): subprocess.run(['taskset', '-a', '-p', '-c', ','.join(map(str, cpus)), str(p)], capture_output=True)
def log(s): print(f"{time.strftime('%H:%M:%S')} {s}", flush=True)
def rates(ta, tb, dt, a0, b0):
    ra, rb = (size(ta) - a0) / dt / BPM, (size(tb) - b0) / dt / BPM
    return ra, rb


ta, tb = trace(A), trace(B); ja, jb = job(A), job(B)
cpa, cpb = list(ja['cpus']), list(jb['cpus'])
log(f"A {A} cpus {cpa} trace {ta}; B {B} cpus {cpb} trace {tb}")
a0, b0, t0 = size(ta), size(tb), time.time(); time.sleep(ALONE)
ra, rb = rates(ta, tb, time.time() - t0, a0, b0)
log(f"alone: A {ra:.2f} moves/s, B {rb:.2f} moves/s")
pair = [cpa[0], cpa[0] + 1]   # the two threads of A's first core
with q.Lock():
    jobs = q.load()
    for x in jobs:
        if x['name'] == A and x['state'] == 'running': x['cpus'] = [pair[0]]
        if x['name'] == B and x['state'] == 'running': x['cpus'] = [pair[1]]
    q.save(jobs)
pin(A, [pair[0]]); pin(B, [pair[1]])
log(f"paired on cpus {pair}")
try:
    a0, b0, t0 = size(ta), size(tb), time.time(); time.sleep(PAIR)
    pa, pb = rates(ta, tb, time.time() - t0, a0, b0)
finally:
    with q.Lock():
        jobs = q.load()
        for x in jobs:
            if x['name'] == A and x['state'] == 'running': x['cpus'] = cpa
            if x['name'] == B and x['state'] == 'running': x['cpus'] = cpb
        q.save(jobs)
    for n, c in ((A, cpa), (B, cpb)):
        try: pin(n, c)
        except StopIteration: pass
    log("reverted to own cpus")
log(f"paired: A {pa:.2f} moves/s, B {pb:.2f} moves/s")
f = (pa / ra + pb / rb) / 2
log(f"each game runs at {f:.3f} of its alone speed when paired; one core gives {f * 2:.2f} times the games it gives with one game")
mpg = 14946   # mean moves per d8 game (n48001, 43 games)
log(f"games per hour per core: alone {3600 * (ra + rb) / 2 / mpg:.2f}, paired {3600 * (pa + pb) / mpg:.2f}")
