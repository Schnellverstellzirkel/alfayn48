import pickle, collections, numpy as np
R=pickle.load(open('reg9.pkl','rb')); vals=[l.split() for l in open('reg9.pkl.states.vals' if False else 'reg9.vals')]
def show(s): return f"{s[0]:2d} | " + ' '.join(f'{x:2d}' if x else ' .' for x in s[1:5]) + ' / ' + ' '.join(f'{x:2d}' if x else ' .' for x in s[5:])
k=0; v0=[]; ok=[]; reg=0; big=[]; dec=collections.Counter(); decreg=0; first=collections.Counter()
for gi,g in enumerate(R):
    rows=vals[k:k+len(g['steps'])]; k+=len(g['steps'])
    if not rows: continue
    v0.append(float(rows[0][0])); ok.append(g['ended']=='changed' and float(rows[-1][0])>=0.99999)
    first[g['steps'][0][0][0]]+=1
    for (s,d),r in zip(g['steps'],rows):
        V=float(r[0])
        if V>=0.99999: continue
        q={m:(float(x) if x!='-' else None) for m,x in zip('LRU',r[1:])}
        qp=q.get(d) if d in 'LRU' else 0.0
        if qp is None: qp=0.0
        rg=V-qp; reg+=rg
        if s[0]==0 and 6 in s[1:]:   # the 64 is in the region and (1,0) is open
            best=max((m for m in q if q[m] is not None), key=lambda m:q[m]); dec[(d,best)]+=1; decreg+=rg
        if rg>0.02: big.append((rg,gi,s,d,q))
v0=np.array(v0); ok=np.array(ok); n=len(v0)
print(f"games {n}: exact value at the 9-cell stage start {100*v0.mean():.2f}%, realized {100*ok.mean():.2f}%, summed regret {100*reg/n:.2f} points per 100 games")
print("tile at (1,0) at the stage start:", dict(first))
print(f"moves with the 64 in the region and (1,0) open: played->best {dict(dec)}, regret {100*decreg/n:.3f} points")
big.sort(key=lambda x:-x[0]); print("largest regrets:")
for b in big[:12]: print(f"  {b[0]:.3f} {show(b[2])} played {b[3]} | " + ' '.join(f"{m} {v:.3f}" if v is not None else f"{m} -" for m,v in b[4].items()))
