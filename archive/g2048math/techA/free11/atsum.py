# atsum.py: free11 boards of won games (before the 2048) and of the 204 free11 losses at the first board reaching tile sum S:
# halving run after the 1024, inversions along the snake path after the 1024 (pairs out of the descending order, empties left out),
# empty cells, and the feeder state. Same sums, so the same material; the question is its order.
import sys, collections, random, statistics as St
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k'); sys.path.insert(0,'.')
from g import *; from snake import feats, feeder
G11='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f11/games11.txt'
rows=[l.split() for l in open(G11)]; random.seed(7)
L=[r for r in rows if r[2]=='0' and r[4]=='f11']; W=random.sample([r for r in rows if r[2]=='1' and int(r[5])>=0],1500)
def inv(p):
    q=[x for x in p[4:] if x]; return sum(1 for i in range(len(q)) for j in range(i+1,len(q)) if q[i]<q[j])
for S in (30400,30560,30640,30700):
    for tag,R in (('lost in f11',L),('won',W)):
        H=[];I=[];E=[];C=collections.Counter(); n=0; later=0
        for r in R:
            s,gi=int(r[0]),int(r[1]); B,A,_=game(s,gi); i11=int(r[5]); end=int(r[6]) if r[2]=='1' else len(B)
            i=next((j for j in range(i11,end) if tsum(B[j])>=S),None)
            if i is None: later+=1; continue
            f=feats(B[i]); n+=1; C[feeder(B[i])]+=1
            if f and f['chain']: H.append(f['halving']); I.append(inv(f['path'])); E.append(f['empty'])
        print(f'sum {S} {tag:12s} n {n:4d} (not reached in free11 {later}) | chain+snake {len(H)/n:.2f} | halving {St.mean(H):.2f} | inversions {St.mean(I):.2f} | empty {St.mean(E):.2f} | aligned {C["aligned"]/n:.2f} reversed {C["reversed"]/n:.2f}')
