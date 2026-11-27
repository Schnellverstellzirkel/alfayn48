import sys, collections, statistics as S
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k'); sys.path.insert(0,'.')
from g import *; from snake import feats
rows=[l.split() for l in open('pick30.txt')]
def stats(tag, boards):
    F=[feats(b) for b in boards]; F=[f for f in F if f]
    print(f'{tag:28s} n {len(F):3d} | chain ok {sum(f["chain"] for f in F)/len(F):.2f} | halving run mean {S.mean(f["halving"] for f in F):.2f} | mono run mean {S.mean(f["mono"] for f in F):.2f} | empty {S.mean(f["empty"] for f in F):.2f}')
for off in (40,25,10):
    L=[]; Wb=[]
    for p in rows:
        s,gi=map(int,p[0].split('_')); B,_,_=game(s,gi); iD=int(p[1]); L.append(B[iD-off])
        s2,g2=map(int,p[7].split('_')); B2,_,_=game(s2,g2); wi=int(p[8]); Wb.append(B2[wi+25-off])
    stats(f'lost at death-{off}', L); stats(f'won at match+{25-off}', Wb)
