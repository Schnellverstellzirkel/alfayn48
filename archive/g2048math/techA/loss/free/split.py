# split.py SET: leave-type boards by game outcome and moves left, with our free value
import sys, pickle, numpy as np
from collections import Counter
s=sys.argv[1]; R=pickle.load(open(f'r2_{s}.pkl','rb')); M=[l.split() for l in open(f'm_{s}.txt')]
L=[r for r in R if r[3]>=0 and r[6] and r[2]-r[3]>=0.01]
c=Counter(); g=Counter(); gm=Counter()
for r in L:
    left=int(M[r[9]][2]); k=('won' if r[0] else 'lost', 'left<=2' if left<=2 else 'left 3-20' if left<=20 else 'left>20', r[7])
    c[k]+=1; g[k]+=r[2]-r[5]
for k in sorted(c): print(s, k, c[k], f"mean gain {g[k]/c[k]:.3f}")
lost_games=len(set(int(M[r[9]][0]) for r in R if not r[0])); dd=len(set(int(M[r[9]][0]) for r in L if not r[0] and int(M[r[9]][2])<=2))
print(f"{s}: lost games with a board in this set {lost_games}; of them with a leave-type board 2 moves or less before death {dd}")
