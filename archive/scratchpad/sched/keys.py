import json, time, collections, os, re
def key(j):
    c = j.get('cmd', [])
    s = ' '.join(c)
    m = re.findall(r'[\w./-]+\.(?:sh|py)\b', s)
    b = os.path.basename(m[0]) if m else os.path.basename(c[0]) if c else '?'
    if b == 'player.sh':
        n = re.search(r'player.sh (\d+)', s); b += ' gpu' if j.get('gpu') else ' cpu'
    return (j.get('kind','').split('_')[0], b)
J = json.load(open('runs/q/jobs.json'))
E = [j for j in J if j['state'] in ('done','failed') and j.get('peak') and j.get('started') and j['ram'] > 4]
c = collections.defaultdict(list)
for j in E: c[key(j)].append(j)
heavy_h = 0; light_h = 0
print("heavy-declared jobs by script: n, declared, peaks (sorted), hours held")
for k, js in sorted(c.items(), key=lambda kv: -sum(x['ended']-x['started'] for x in kv[1])):
    h = sum(x['ended']-x['started'] for x in js)/3600; pk = sorted(round(x['peak'],1) for x in js)
    if max(pk) <= 3.5: light_h += h
    heavy_h += h
    if h > 0.3: print(f"  {str(k):40s} n={len(js):3d} decl={sum(x['ram'] for x in js)/len(js):4.1f} peaks {pk[0]}..{pk[len(pk)//2]}..{pk[-1]}  {h:5.1f} h")
print(f"heavy-slot hours {heavy_h:.1f}, of which by scripts whose every peak was <= 3.5 GB: {light_h:.1f}")
