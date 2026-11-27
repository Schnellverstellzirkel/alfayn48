# mkpool4.py: pools for the two failure classes of 2026-11-25 04:30. fv4: dead1.txt boards (our move dies on the next spawn with 0.9,
# a safe move exists); alt = the first safe move. fv5: hd.txt boards where the Down keeps the 16384 8192 4096 row and lands the head
# on r1c3 next to 2^(m-1); first such board of each game; alt = Down. Both write fv.sh boards.txt (j set game won left sum empty board
# played alt cls freegain) and K copies of each afterstate.
import sys, os, numpy as np
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import cells
exec(open('dead1.py').read().split("sh=np.arange")[0].split("from collections import Counter")[1])
K=96
def pack(c): return sum(v<<(4*i) for i,v in enumerate(c))
def write(out,B):
    os.makedirs(out,exist_ok=True)
    with open(f'{out}/boards.txt','w') as f:
        for j,b in enumerate(B): f.write(' '.join(map(str,[j]+b))+'\n')
    np.repeat(np.array([int(b[8],16) for b in B],dtype='<u8'),K).tofile(f'{out}/pool_alt.bin')
    np.repeat(np.array([int(b[7],16) for b in B],dtype='<u8'),K).tofile(f'{out}/pool_played.bin')
    print(out,len(B),"boards")
B=[]
for l in open('dead1.txt'):
    g,w,left,s,bh,p,kp,alts=l.split(); c=cells(int(bh,16)); a=int(alts[0])
    B.append(['dead',g,w,left,s,c.count(0),bh,f"{pack(mv(c,int(p))):016x}",f"{pack(mv(c,a)):016x}",'dead',kp])
write('fv4',B)
B=[]; seen=set()
for l in open('hd.txt'):
    g,w,left,s,bh,p,dn=l.split(); c=cells(int(bh,16)); d=cells(int(dn,16))
    if d[:3]!=[14,13,12] or g in seen or int(p)<0: continue
    seen.add(g); B.append(['hd',g,w,left,s,c.count(0),bh,f"{pack(mv(c,int(p))):016x}",dn,'hd',c[3]])
write('fv5',B)
from collections import Counter; print("fv5 by won:",Counter(b[2] for b in B),"by head:",Counter(b[10] for b in B))
