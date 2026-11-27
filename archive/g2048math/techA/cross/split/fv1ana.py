# fv1ana.py: per parting board, the record's move minus ours under our player (K paired), split by who won the split game.
import numpy as np
def g(h):
    h=int(h,16); c=[(h>>(4*i))&15 for i in range(16)]
    return ' / '.join(' '.join(f"{1<<v if v else '.'}" for v in c[4*r:4*r+4]) for r in range(4))
B=[l.split() for l in open('fv1/boards.txt')]
A=np.array([l.startswith('1') for l in open('fv1/out_alt.out')],float); P=np.array([l.startswith('1') for l in open('fv1/out_played.out')],float)
K=len(A)//len(B); A=A.reshape(len(B),K); P=P.reshape(len(B),K); d=A-P
for cls in ('rec','ours','all'):
    s=[i for i,b in enumerate(B) if cls=='all' or b[10]==cls]; x=d[s].ravel()
    print(f"split won by {cls}: {len(s)} boards, record's move {A[s].mean():.4f}, ours {P[s].mean():.4f}, record minus ours {x.mean():+.4f} +- {x.std(ddof=1)/np.sqrt(len(x)):.4f}")
for i,b in enumerate(B):
    print(f"  j {b[0]:>2} won by {b[10]:4} {b[2]} sum {b[5]}: record {A[i].mean():.3f} ours {P[i].mean():.3f} diff {d[i].mean():+.3f} +- {d[i].std(ddof=1)/np.sqrt(K):.3f} | {g(b[7])}")
