import json, time, collections
U = [json.loads(l) for l in open('runs/q/util.jsonl')]
U = [u for u in U if 'roles' in u and u.get('busy') is not None and u['t'] > time.time() - 10*3600]
print("idle threads inside jobs, by role (given = 2 per core), last 10 h:")
g = collections.defaultdict(lambda: [0.0, 0.0, 0.0, 0.0])
for u in U:
    for r, x in u['roles'].items():
        a = g[r]; a[0] += 2*(x['cores']-x['fcores']); a[1] += x['thr']-x['fthr']; a[2] += 2*x['fcores']; a[3] += x['fthr']
n = len(U)
for r, a in g.items(): print(f"  {r:6s} jobs: given {a[0]/n:4.1f} used {a[1]/n:4.1f} idle {(a[0]-a[1])/n:4.1f} | fillers: given {a[2]/n:4.1f} used {a[3]/n:4.1f}")
print(f"  machine: busy {sum(u['busy'] for u in U)/n:.1f} of 16, avail {sum(u['avail'] for u in U)/n:.1f} GB")
J = json.load(open('runs/q/jobs.json'))
E = [j for j in J if j['state'] in ('done','failed') and j.get('peak') and j.get('ended',0) > time.time()-36*3600 and j.get('started')]
print("\nended jobs, last 36 h: declared against peak, by class")
c = collections.defaultdict(list)
for j in E:
    k = (j.get('kind'), 'gpu' if j.get('gpu') else 'cpu', 'filler' if j.get('filler') else '', 'heavy' if j['ram'] > 4 else 'small')
    c[k].append(j)
print("  class                          n   decl  peak(avg)  peak(max)  waste GB*h  cpu/thread-wall")
for k, js in sorted(c.items(), key=lambda kv: -sum((x['ram']-x['peak'])*(x['ended']-x['started']) for x in kv[1])):
    w = sum((x['ram']-x['peak'])*(x['ended']-x['started']) for x in js)/3600
    eff = sum(x.get('cpu',0) for x in js)/max(1,sum(len(x.get('cpus',[]) or [1])*(x['ended']-x['started']) for x in js))
    print(f"  {str(k):30s} {len(js):3d}  {sum(x['ram'] for x in js)/len(js):5.1f}  {sum(x['peak'] for x in js)/len(js):6.1f}  {max(x['peak'] for x in js):8.1f}  {w:9.1f}  {eff:6.2f}")
