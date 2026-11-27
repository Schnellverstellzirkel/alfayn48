import pickle, sys, collections, numpy as np
sys.path.insert(0,'.'); from solve import V, goal
R=[g for g in pickle.load(open('reg16.pkl','rb')) if g['steps']]
def show(s): return ' '.join(f'{x:2d}' if x else ' .' for x in s[:4]) + ' / ' + ' '.join(f'{x:2d}' if x else ' .' for x in s[4:])
rows=[]
for g in R:
    s0=g['steps'][0][0]; v0=V(s0); last=g['steps'][-1]
    real=g['ended']=='changed' and goal(last[0]); dmove=any(d=='D' for _,d in g['steps'])
    rows.append((v0,real,g['ended'],dmove,g['won'],s0,sum(1<<x for x in s0 if x)))
v=np.array([r[0] for r in rows]); ok=np.array([r[1] for r in rows]); won=np.array([r[4] for r in rows]); dm=np.array([r[3] for r in rows])
print(f"real success (a merge up into row 1): {100*ok.mean():.2f}%, exact value {100*v.mean():.2f}%, games with a down move in the stage {dm.sum()}, of which won {won[dm].sum()}")
for lo,hi in ((0,0.9),(0.9,0.97),(0.97,0.99),(0.99,0.999),(0.999,1.01)):
    m=(v>=lo)&(v<hi)
    if m.sum(): print(f"  exact value {lo}-{hi}: n {m.sum():5d} mean value {v[m].mean():.3f} real success {ok[m].mean():.3f} won the game {won[m].mean():.3f}")
print("entry region sum:", collections.Counter(r[6] for r in rows).most_common(6))
print("lowest-value entries:")
for r in sorted(rows)[:15]: print(f"  {r[0]:.3f} {show(r[5])} success {r[1]} won {r[4]}")
# empties at entry vs value
for e in range(5):
    m=np.array([r[5].count(0)==e for r in rows])
    if m.sum(): print(f"  empties {e}: n {m.sum()} value {v[m].mean():.4f} success {ok[m].mean():.4f}")
import collections
i0=[g['i0'] for g in R]; print("moves from the stage start to the 30720 crossing:", np.percentile(i0,[10,50,90]))
s0sum=collections.Counter(r[6] for r in rows); print("region sum at the stage start:", s0sum.most_common(8))
