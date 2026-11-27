# mkpool7.py: fv7 = the flip of fv6. Boards of the narrow fork (row 0 = 16384 8192 4096 2048, row 1 = 512 256 128 64, Down drops
# the 2048 unmerged, a keep move exists, 0 or 1 empty cells) where we KEPT the row; the first such board of each game, 240 games
# spread over the trace; alt = Down, played = our keep move. fv.sh layout; cls = empty count + 'U' if Up merges in column 3.
import sys, os, numpy as np
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import cells
exec(open('dead1.py').read().split("sh=np.arange")[0].split("from collections import Counter")[1])
K=96; pack=lambda c: sum(v<<(4*i) for i,v in enumerate(c)); C=[]; seen=set()
for l in open('fork2.txt'):
    g,w,k,s,b,p,keep,r1=l.split()
    if r1!='9' or p=='3' or g in seen: continue
    c=cells(int(b,16))
    if c.count(0)>1: continue
    seen.add(g); up=mv(c,2); um=up.count(0)>c.count(0)
    C.append(['flip',g,w,0,s,c.count(0),b,f"{pack(mv(c,int(p))):016x}",f"{pack(mv(c,3)):016x}",f"e{c.count(0)}{'U' if um else 'n'}_{'LRUD'[int(p)]}",0])
B=[C[int(i)] for i in np.linspace(0,len(C)-1,240)]
os.makedirs('fv7',exist_ok=True)
with open('fv7/boards.txt','w') as f:
    for j,b in enumerate(B): f.write(' '.join(map(str,[j]+b))+'\n')
np.repeat(np.array([int(b[8],16) for b in B],dtype='<u8'),K).tofile('fv7/pool_alt.bin')
np.repeat(np.array([int(b[7],16) for b in B],dtype='<u8'),K).tofile('fv7/pool_played.bin')
from collections import Counter; print(len(C),"candidate games,",len(B),"boards:",Counter(b[9] for b in B))
