import pickle, sys, collections
sys.path.insert(0, sys.argv[2]); from solve import V, Q, move, qs, M, goal
R=pickle.load(open(sys.argv[1],'rb'))
def show(s): return ' '.join(f'{x:2d}' if x else ' .' for x in s[:4]) + ' / ' + ' '.join(f'{x:2d}' if x else ' .' for x in s[4:])
ev=0; ok=0; reg=0; big=[]; byt=collections.defaultdict(float); bymv=collections.Counter(); nst=0
for gi,g in enumerate(R):
    if not g['steps']: continue
    v0=V(g['steps'][0][0]); ev+=v0; ok+=g['ended']=='changed'
    for t,(s,d) in enumerate(g['steps']):
        vs=V(s)
        if goal(s): break
        q=Q(move(s,d)) if d in 'LRU' and move(s,d)!=s else 0.0
        r=vs-q; reg+=r; nst+=1; byt[min(t,30)]+=r
        if r>1e-4: big.append((r,gi,t,s,d,qs(s)))
n=len([g for g in R if g['steps']])
print(f"games {n}: exact value at entry, sum {ev:.1f} ({100*ev/n:.2f}%), realized {ok} ({100*ok/n:.2f}%), summed regret of the played moves {reg:.2f} ({100*reg/n:.2f} points), steps {nst}, states solved {len(M)}")
print("regret by move index t (points per 100 games):", ' '.join(f"{t}:{100*byt[t]/n:.3f}" for t in sorted(byt)))
big.sort(key=lambda x:-x[0])
print(f"moves with regret > 0.0001: {len(big)}; their total {sum(b[0] for b in big):.2f}")
dist=collections.Counter((b[4], max((k for k,v in b[5].items() if v is not None), key=lambda k:b[5][k])) for b in big)
print("played -> best:", dict(dist))
for b in big[:40]:
    print(f"  regret {b[0]:.3f} game {b[1]} t {b[2]:3d} | {show(b[3])} | played {b[4]} | " + ' '.join(f"{k} {v:.3f}" if v is not None else f"{k} -" for k,v in b[5].items()))
pickle.dump(big,open(sys.argv[1]+'.big','wb'))
