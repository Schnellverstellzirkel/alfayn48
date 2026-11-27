#!/usr/bin/env python3
"""cardrate.py: every 60 s, the shared card clients that run, the card use, and the games their luck processes wrote
(lines added to the --out files they hold open). One line a minute to cardrate.log. Scheduling agent, 2026-11-23."""
import json, os, time, subprocess
Q = '/home/amipo/workspace/Glass-of-water/g2048/runs/q'
LOG = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'cardrate.log')
seen = {}   # out file -> lines at the last sample
def pids(j):
    try: return [int(p) for p in open(j['cgroup'] + '/cgroup.procs').read().split()]
    except Exception: return []
def outs(pid):
    r = set()
    try:
        for fd in os.listdir(f'/proc/{pid}/fd'):
            try: t = os.readlink(f'/proc/{pid}/fd/{fd}')
            except OSError: continue
            if t.endswith('.log') and '/runs/q/' not in t: r.add(t)
    except OSError: pass
    return r
def lines(f):
    """games done so far: the last 'progress N/M games' line of a luck log"""
    import re
    try: d = open(f, 'rb').read()[-4000:].decode('utf8', 'replace')
    except OSError: return None
    m = re.findall(r'progress (\d+)/\d+ games', d)
    return int(m[-1]) if m else None
while True:
    t0 = time.time(); us = []
    for _ in range(30):
        try: us.append(float(subprocess.run(['nvidia-smi', '--query-gpu=utilization.gpu', '--format=csv,noheader,nounits'], capture_output=True, text=True, timeout=10).stdout.split()[0]))
        except Exception: pass
        time.sleep(2)
    try: jobs = json.load(open(Q + '/jobs.json'))
    except Exception: continue
    cl = [j for j in jobs if j.get('gshared') and j['state'] == 'running']
    plain = [j['name'] for j in jobs if j['state'] == 'running' and not j.get('gshared') and j.get('gpu', 0) >= 1000]
    games = 0; files = set()
    for j in cl:
        for p in pids(j): files |= outs(p)
    for f in files:
        n = lines(f)
        if n is None: continue
        if f in seen: games += (n - seen[f]) if n >= seen[f] else n   # a new run in the same file starts again from 0
        seen[f] = n
    rec = dict(t=time.strftime('%H:%M:%S'), clients=len(cl), cores=sum(len(j.get('corelist', [])) for j in cl), plain=plain,
               card=round(sum(us) / len(us), 1) if us else None, games=games, files=len(files))
    with open(LOG, 'a') as f: f.write(json.dumps(rec) + '\n')
