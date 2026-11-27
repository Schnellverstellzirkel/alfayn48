# vtana.py DIR: value curves of the lost games in DIR (points.txt j game dl sum afterstate; out.out, K rows a point). Per game the
# win rate at each point from the arrival to death; where it first falls under 0.5 and 0.2; the biggest single fall between two
# neighbouring points. Writes falls.txt (game dl_from dl_to v_from v_to).
import sys, numpy as np
from collections import defaultdict, Counter
D=sys.argv[1]; P=[l.split() for l in open(f'{D}/points.txt')]
W=np.array([l.startswith('1') for l in open(f'{D}/out.out')],float); K=len(W)//len(P); V=W.reshape(len(P),K).mean(1)
G=defaultdict(list)
for p,v in zip(P,V): G[int(p[1])].append((int(p[2]),v,int(p[3])))
f=open(f'{D}/falls.txt','w'); u5=Counter(); u2=Counter(); big=[]
for g,L in G.items():
    L.sort(key=lambda x:-x[0])
    print(g, ' '.join(f"{dl}:{v:.2f}" for dl,v,_ in L))
    a5=next((dl for dl,v,_ in L if v<0.5),None); a2=next((dl for dl,v,_ in L if v<0.2),None)
    u5[None if a5 is None else min(a5//12*12,240)]+=1; u2[None if a2 is None else min(a2//12*12,240)]+=1
    fa=max(range(len(L)-1),key=lambda i:L[i][1]-L[i+1][1]); big.append(L[fa][1]-L[fa+1][1])
    f.write(f"{g} {L[fa][0]} {L[fa+1][0]} {L[fa][1]:.3f} {L[fa+1][1]:.3f}\n")
print("K",K,"; value at the arrival point: mean",np.mean([sorted(L,key=lambda x:-x[0])[0][1] for L in G.values()]))
print("first point under 0.5, by moves before death (12-move bins):",sorted(u5.items(),key=lambda x:(x[0] is None,x[0])))
print("first point under 0.2:",sorted(u2.items(),key=lambda x:(x[0] is None,x[0])))
print("biggest single fall between neighbouring points: mean",np.mean(big),"; quartiles",np.percentile(big,[25,50,75]))
