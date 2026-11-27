import json, time, collections, re, os
J = json.load(open('runs/q/jobs.json')); T0 = time.time() - 12*3600
c = collections.defaultdict(lambda: [0.0, 0.0, 0])
lightheavy = 0.0
for j in J:
    if not j.get('started') or j['state'] not in ('done', 'failed', 'running'): continue
    end = j.get('ended') or time.time(); st = max(j['started'], T0)
    if end <= T0: continue
    w = (end - st) / 3600; thr = len(j.get('cpus') or []) or 2*j.get('cores', 1)
    frac = j.get('cpu', 0) / max(1, thr * (end - j['started']))
    k = (j.get('kind', '?').split('_')[0], 'gpu' if j.get('gpu') else 'cpu', 'filler' if j.get('filler') else '-')
    c[k][0] += thr * w; c[k][1] += thr * w * min(1, frac); c[k][2] += 1
    if j['ram'] > 4 and not j.get('filler') and j.get('peak', 9) <= 3.5: lightheavy += w
print("last 12 h: thread-hours given and idle by class")
tot = 0
for k, (g, u, n) in sorted(c.items(), key=lambda kv: -(kv[1][0] - kv[1][1])):
    tot += g - u; print(f"  {str(k):28s} jobs {n:3d}  given {g:6.1f}  used {u:6.1f}  idle {g-u:5.1f}")
print(f"  idle thread-hours inside jobs: {tot:.1f} of {16*12} machine thread-hours")
print(f"heavy-declared non-filler jobs with peak <= 3.5 GB: {lightheavy:.1f} h of heavy slot")
