# ana.py: free12 round-0 V_L per legal move on the last 40 decisions of our 107 lost root games (late/r0.txt), joined with
# probe_late.txt. Lists decisions where our move's V_L is under the best move's by more than GAP (0.01), with held shares.
import sys, re
from collections import defaultdict
GAP=float(sys.argv[1]) if len(sys.argv)>1 else 0.01
board={}
for l in open('probe_late.txt'):
    if l.startswith('#'): continue
    g,m,mv,af,b=l.split(); board[(g,m)]=b
D=defaultdict(dict)
for l in open('r0.txt'):
    if not l.startswith('probe '): continue
    x=re.match(r'probe (\S+) (\S+) (\S+) ([0-9a-f]+): V_L ([\d.]+) V_U ([\d.]+) held ([\d.]+)',l)
    g,m,mv,af,vl,vu,h=x.groups(); D[(g,m)][mv]=(float(vl),float(vu),float(h),af)
def grid(h):
    h=int(h,16); c=[(h>>(4*i))&15 for i in range(16)]
    return ' / '.join(' '.join(f"{1<<v if v else '.'}" for v in c[4*r:4*r+4]) for r in range(4))
rows=[]; nd=0; nheld=0; gaps=[]
for (g,m),mv in D.items():
    nd+=1; ours=[k for k in mv if k.endswith('*')]
    if not ours: continue
    o=ours[0]; best=max(mv,key=lambda k:mv[k][0]); gap=mv[best][0]-mv[o][0]
    allheld=all(v[2]>=0.999 for v in mv.values()); nheld+=allheld
    gaps.append((gap,allheld))
    if gap>GAP: rows.append((gap,g,int(m),o[0],best.rstrip('*'),mv[o][0],mv[best][0],mv[o][2],mv[best][2],board[(g,m)]))
print(f"{nd} decisions, {nheld} with every move's children all held; ours under the best by more than {GAP}: {len(rows)} "
      f"({sum(1 for r in rows if r[7]>=0.999 and r[8]>=0.999)} with both moves fully held); games with such a board: {len(set(r[1] for r in rows))}")
for lo,hi in ((0,1e-4),(1e-4,1e-3),(1e-3,0.01),(0.01,0.03),(0.03,0.1),(0.1,1.01)):
    print(f"  gap {lo:g} to {hi:g}: {sum(1 for x,a in gaps if lo<=x<hi)} decisions, {sum(1 for x,a in gaps if lo<=x<hi and a)} fully held")
print("gap game moves_to_death ours best V_L(ours) V_L(best) held(ours) held(best) board")
for r in sorted(rows,reverse=True): print(f"{r[0]:.4f} g{r[1]} m{r[2]} {r[3]} {r[4]} {r[5]:.4f} {r[6]:.4f} {r[7]:.3f} {r[8]:.3f} | {grid(r[9])}")
