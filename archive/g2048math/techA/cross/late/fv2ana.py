# fv2ana.py: free12's move minus ours under our player (K paired) on the 61 gap boards, by gap class and per board.
import numpy as np
def g(h):
    h=int(h,16); c=[(h>>(4*i))&15 for i in range(16)]
    return ' / '.join(' '.join(f"{1<<v if v else '.'}" for v in c[4*r:4*r+4]) for r in range(4))
B=[l.split() for l in open('fv2/boards.txt')]
A=np.array([l.startswith('1') for l in open('fv2/out_alt.out')],float); P=np.array([l.startswith('1') for l in open('fv2/out_played.out')],float)
K=len(A)//len(B); A=A.reshape(len(B),K); P=P.reshape(len(B),K); d=A-P
for lab,s in (("gap over 0.01",[i for i,b in enumerate(B) if float(b[11])>0.01]),("gap 0.001 to 0.01",[i for i,b in enumerate(B) if float(b[11])<=0.01]),("all",list(range(len(B))))):
    x=d[s].ravel(); print(f"{lab}: {len(s)} boards, free12's move {A[s].mean():.4f}, ours {P[s].mean():.4f}, free12 minus ours {x.mean():+.4f} +- {x.std(ddof=1)/np.sqrt(len(x)):.4f}; boards over +0.05: {(d[s].mean(1)>0.05).sum()}, under -0.05: {(d[s].mean(1)<-0.05).sum()}")
r=np.corrcoef([float(b[11]) for b in B],d.mean(1))[0,1]; print(f"correlation of the free12 gap with the live difference over boards: {r:+.3f}")
for i in np.argsort(-d.mean(1)):
    b=B[i]; print(f"  {d[i].mean():+.3f} +- {d[i].std(ddof=1)/np.sqrt(K):.3f} gap {b[11]} g{b[2]} m{b[4]} {b[10]} | {g(b[7])}")
