import pickle, sys, collections
sys.path.insert(0,'.'); from solve import V, goal
def show(s): return ' '.join(f'{x:2d}' if x else ' .' for x in s[:4]) + ' / ' + ' '.join(f'{x:2d}' if x else ' .' for x in s[4:])
for name in sys.argv[1:]:
    R=pickle.load(open(name,'rb')); nd=0; won=0; vals=[]; cols=collections.Counter(); ex=[]; ndead=0
    for g in R:
        if not g['steps']: continue
        ndead+=g['ended']=='dead'
        for t,(s,d) in enumerate(g['steps']):
            if d=='D':
                nd+=1; won+=g['won']; vals.append(V(s))
                c=tuple(i for i in range(4) if s[i]==0 or s[i+4]==0 or s[i]==s[i+4]); cols[c]+=1
                if len(ex)<8: ex.append((show(s),V(s),g['won']))
                break
    n=len(R); import numpy as np
    print(f"{name}: games {n}, died inside the frame {ndead} ({100*ndead/n:.2f}%), games with a D move {nd} ({100*nd/n:.1f}%), won {won} ({100*won/max(nd,1):.1f}%), exact frozen value where D was played: median {np.median(vals):.3f}, mean {np.mean(vals):.3f}")
    print("   columns that can move down:", cols.most_common(6))
    for e in ex: print("   ", e)
