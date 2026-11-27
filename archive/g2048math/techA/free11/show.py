import sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
def row(b): 
    c=cells(b); return ' / '.join(' '.join(f'{(1<<v) if v else ".":>5}' for v in c[4*r:4*r+4]) for r in range(4))
for l in open('pick30.txt').read().splitlines()[int(sys.argv[1]):int(sys.argv[2])]:
    p=l.split(); g=p[0]; iD=int(p[1]); s,gi=map(int,g.split('_')); B,A,_=game(s,gi)
    print('== LOST',g,'death sum',p[2])
    for k in (40,25,10,3,0): print(f'  -{k:2d} {tsum(B[iD-k])}: {row(B[iD-k])}')
    w=p[7]; wi=int(p[8]); s2,g2=map(int,w.split('_')); B2,A2,_=game(s2,g2)
    print('   WON',w)
    for k in (0,15,30,45): 
        if wi+k<len(B2): print(f'  +{k:2d} {tsum(B2[wi+k])}: {row(B2[wi+k])}')
