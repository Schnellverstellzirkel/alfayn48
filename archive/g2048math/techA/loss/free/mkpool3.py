# mkpool3.py OUTDIR K NMAX SETS...: off-row boards of model A (corner pair fixed): A's best move takes a row tile (cell 2 or 3) off and
# beats every row-keeping move by 0.01+, our move keeps the row. One board a game, largest A gain first. boards.txt: j set game won left
# sum empty board played alt cls gain (cls = cells moved, e.g. c3); pools of K oriented afterstates each.
import sys, pickle, numpy as np, os
exec(open('ana.py').read().split("M=[l.split()")[0].split("G,K=int(sys.argv[1]),int(sys.argv[2])")[1])
out=sys.argv[1]; K=int(sys.argv[2]); NM=int(sys.argv[3]); os.makedirs(out,exist_ok=True); C=[]
for s in sys.argv[4:]:
    R=pickle.load(open(f'r3_{s}.pkl','rb')); M=[l.split() for l in open(f'm2_{s}.txt')]
    for r in R:
        won,left,sm,emp,va,vb,qp,kp,vk,dl,off,li,p,t23=r
        if vk<0 or not kp or va-vk<0.01 or dl<0: continue
        m=M[li]; c=cells(int(m[4],16)); a=mv(c,dl); ab=sum(e<<(4*i) for i,e in enumerate(a))
        C.append((-(va-qp), s, int(m[0]), won, left, sm, emp, m[4], m[5], f"{ab:016x}", 'c'+''.join(map(str,off)), va-qp))
C.sort(); seen=set(); B=[]
for x in C:
    if x[2] in seen: continue
    seen.add(x[2]); B.append(x)
    if len(B)>=NM: break
with open(f'{out}/boards.txt','w') as f:
    for j,x in enumerate(B): f.write(f"{j} {x[1]} {x[2]} {x[3]} {x[4]} {x[5]} {x[6]} {x[7]} {x[8]} {x[9]} {x[10]} {x[11]:.4f}\n")
np.repeat(np.array([int(x[9],16) for x in B],dtype='<u8'),K).tofile(f'{out}/pool_alt.bin')
np.repeat(np.array([int(x[8],16) for x in B],dtype='<u8'),K).tofile(f'{out}/pool_played.bin')
from collections import Counter; print(len(C),"candidates;",len(B),"boards:",Counter(x[10] for x in B), Counter(x[1] for x in B))
