# revshare.py: feeder state (aligned, reversed, middle, empty, no structure) k moves before the end of free11: for won games the end
# is the first board with the 2048 (i12), for the 204 free11 losses it is death. Also the halving run length and the empty cells.
import sys, collections, random, statistics as S
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k'); sys.path.insert(0,'.')
from g import *; from snake import feeder, feats
G11='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f11/games11.txt'
rows=[l.split() for l in open(G11)]; random.seed(7)
L=[r for r in rows if r[2]=='0' and r[4]=='f11']; W=random.sample([r for r in rows if r[2]=='1' and int(r[5])>=0],1000)
for tag,R in (('lost in f11',L),('won',W)):
    for k in (60,40,25,10,3):
        C=collections.Counter(); H=[]
        for r in R:
            s,gi=int(r[0]),int(r[1]); B,A,_=game(s,gi); end=int(r[6]) if r[2]=='1' else len(B)-1; i=end-k
            if i<int(r[5]): C['before f11']+=1; continue
            C[feeder(B[i])]+=1; f=feats(B[i]); 
            if f and f['chain']: H.append(f['halving'])
        n=sum(v for kk,v in C.items() if kk!='before f11')
        print(f'{tag:12s} end-{k:2d}: ' + ' '.join(f'{kk} {100*C[kk]/n:.0f}%' for kk in ('aligned','reversed','middle','empty',None)) + f' | halving mean {S.mean(H):.2f} | n {n}')
