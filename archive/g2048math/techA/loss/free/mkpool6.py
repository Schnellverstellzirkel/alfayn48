# mkpool6.py: fv6 = the first move of each shape-2/3 game that drops the 2048 off r0c3 (drop23.txt, always Down), one row per legal
# move that keeps 16384 8192 4096 2048 on c0..c3; alt = that keep move, played = our Down. fv.sh boards.txt layout.
import sys, os, numpy as np
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import cells
exec(open('dead1.py').read().split("sh=np.arange")[0].split("from collections import Counter")[1])
K=96; pack=lambda c: sum(v<<(4*i) for i,v in enumerate(c)); B=[]
for l in open('drop23.txt'):
    gi,w,shp,k,ka,s,bh,p,keep=l.split()
    if keep=='-': continue
    c=cells(int(bh,16))
    for a in keep: B.append(['drop',gi,w,int(ka)-int(k),s,c.count(0),bh,f"{pack(mv(c,int(p))):016x}",f"{pack(mv(c,int(a))):016x}",shp+'_'+"LRUD"[int(a)],len(keep)])
os.makedirs('fv6',exist_ok=True)
with open('fv6/boards.txt','w') as f:
    for j,b in enumerate(B): f.write(' '.join(map(str,[j]+b))+'\n')
np.repeat(np.array([int(b[8],16) for b in B],dtype='<u8'),K).tofile('fv6/pool_alt.bin')
np.repeat(np.array([int(b[7],16) for b in B],dtype='<u8'),K).tofile('fv6/pool_played.bin')
print(len(B),"rows")
