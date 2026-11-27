import json, pickle, re, os, time, collections
D = os.path.dirname(os.path.abspath(__file__))
calls = pickle.load(open(D + '/calls.pkl', 'rb'))
J = [j for j in json.load(open('/home/amipo/workspace/Glass-of-water/g2048/runs/q/jobs.json')) if isinstance(j, dict)]
ERR = re.compile(r"panicked at|Traceback \(most recent|CUDA error|Segmentation fault|core dumped|^Killed|: Killed|out of memory|No such file or directory")
def tq(n):
    m = re.search(r'_(\d{4})_(\d{6})_(\d+)$', n)
    return (time.mktime(time.strptime('2026' + m.group(1) + m.group(2), '%Y%m%d%H%M%S')), int(m.group(3))) if m else (None, None)
byt = collections.defaultdict(list)
for j in J:
    t, p = tq(j['name'])
    if t: byt[int(t)].append(j)
hits = []
for cid, c in calls.items():
    r = c.get('res', '')
    if not ERR.search(r, re.M) and not re.search(ERR.pattern, r, re.M): continue
    # jobs whose qrun started during this call (from the call time to 2 h later for foreground calls)
    js = [j for t in range(int(c['t']) - 5, int(c['t']) + 7200) for j in byt.get(t, [])]
    js = [j for j in js if j['state'] == 'done' and j.get('code') == 0 and j.get('ended') and j['ended'] <= c['t'] + 7300]
    for j in js:
        w = [x for x in j['cmd'] if '/' in x or x.endswith(('.sh', '.py'))]
        tk = os.path.basename(w[0].split()[0]) if w else j['cmd'][0]
        if tk and tk in c['cmd']:
            el = [l.strip()[:140] for l in r.splitlines() if re.search(ERR.pattern, l)]
            hits.append((j['name'], c['ag'][6:12], tk, round(j['wall']), round(j.get('cpu') or 0), el[:2]))
seen = set()
for h in sorted(hits):
    if h[0] in seen: continue
    seen.add(h[0]); print(h)
print(len(seen), 'exit-0 jobs inside calls whose output has a strong error line')
