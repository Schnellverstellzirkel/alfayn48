# mkpool.py OUTDIR K NMAX SETS...: leave-type boards (stay cost >= 0.01 in the free model, our move keeps the walls) from the r2 pickles
# of the sets "G_K", top and mid classes first, then tail, at most NMAX boards; one board per (game, set) at most, so games do not repeat.
# Writes boards.txt (j set game won left sum empty board played alt cls freegain) and pool_alt.bin / pool_played.bin, K afterstates each.
import sys, pickle, numpy as np, os
exec(open('ana.py').read().split("M=[l.split()")[0].split("G,K=int(sys.argv[1]),int(sys.argv[2])")[1])
out=sys.argv[1]; K=int(sys.argv[2]); NM=int(sys.argv[3]); os.makedirs(out,exist_ok=True)
C=[]
for s in sys.argv[4:]:
    G,Kw=map(int,s.split('_')); R=pickle.load(open(f'r2_{s}.pkl','rb')); M=[l.split() for l in open(f'm_{s}.txt')]
    for r in R:
        won,emp,best,bk,bl,qp,kp,cls,mvd,li,p,dl,sm=r
        if bk<0 or not kp or best-bk<0.01 or dl<0 or bl<best-1e-9: continue
        if os.environ.get('CLS') and cls not in os.environ['CLS'].split(','): continue
        m=M[li]; c=cells(int(m[4],16)); a=mv(c,dl); ab=sum(e<<(4*i) for i,e in enumerate(a))
        C.append(((0 if cls=='top' else 1 if cls=='mid' else 2), -(best-qp), s, int(m[0]), won, int(m[2]), sm, emp, m[4], m[5], f"{ab:016x}", cls, best-qp))
C.sort(key=lambda x:(x[0],x[1])); seen=set(); B=[]
for x in C:
    if (x[3]) in seen: continue
    seen.add(x[3]); B.append(x)
    if len(B)>=NM: break
with open(f'{out}/boards.txt','w') as f:
    for j,x in enumerate(B): f.write(f"{j} {x[2]} {x[3]} {x[4]} {x[5]} {x[6]} {x[7]} {x[8]} {x[9]} {x[10]} {x[11]} {x[12]:.4f}\n")
np.repeat(np.array([int(x[10],16) for x in B],dtype='<u8'),K).tofile(f'{out}/pool_alt.bin')
np.repeat(np.array([int(x[9],16) for x in B],dtype='<u8'),K).tofile(f'{out}/pool_played.bin')
from collections import Counter; print(len(C),"candidates;",len(B),"boards:",Counter(x[11] for x in B), Counter(x[2] for x in B))
