# invana.py: our player from the record's 30720 arrivals (alt) and from 296 of our rows (played), K each; win by geometry.
import numpy as np
from collections import defaultdict
B=[l.split() for l in open('inv/boards.txt')]
A=np.array([l.startswith('1') for l in open('inv/out_alt.out')],float); P=np.array([l.startswith('1') for l in open('inv/out_played.out')],float)
K=len(A)//len(B); A=A.reshape(len(B),K); P=P.reshape(len(B),K)
se=lambda x:np.sqrt(x.mean()*(1-x.mean())/x.size)
print(f"our player from the record's arrivals {A.mean():.4f} +- {se(A):.4f} ({len(B)} boards, K {K}); from our rows {P.mean():.4f} +- {se(P):.4f}")
G=defaultdict(list)
for i,b in enumerate(B): G[b[7]].append(i)
for g,ix in sorted(G.items(),key=lambda x:-len(x[1]))[:8]:
    x=A[ix]; print(f"   {g}: {len(ix)} boards, our player {x.mean():.4f} +- {se(x):.4f}; record source win {np.mean([int(B[i][3]) for i in ix]):.3f}")
for s in ('rerd','reree'):
    ix=[i for i,b in enumerate(B) if b[1]==s]; x=A[ix]; print(f"   from {s}: {len(ix)} boards, our player {x.mean():.4f} +- {se(x):.4f}")
