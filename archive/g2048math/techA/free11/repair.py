# repair.py: on free11 boards where the feeder has just misaligned (previous board aligned, this one not, chain and snake held), is
# there a legal move whose afterstate has the feeder aligned again (a repair), does the live player play one, and how many moves until
# the feeder is aligned again; won games (sample of 1,500) against the 204 free11 losses. Writes rep_boards.txt for survd.
import sys, collections, random, statistics as St
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k'); sys.path.insert(0,'.')
from g import *; from snake import feeder, feats
G11='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f11/games11.txt'
rows=[l.split() for l in open(G11)]; random.seed(7)
L=[r for r in rows if r[2]=='0' and r[4]=='f11']; W=random.sample([r for r in rows if r[2]=='1' and int(r[5])>=0],1500)
out=open('rep_boards.txt','w')
for tag,R in (('lost in f11',L),('won',W)):
    C=collections.Counter(); T=[]
    for r in R:
        s,gi=int(r[0]),int(r[1]); B,A,_=game(s,gi); i11=int(r[5]); end=int(r[6]) if r[2]=='1' else len(B)-1
        st=[feeder(B[i]) for i in range(i11,end)]
        for j in range(1,len(st)):
            if st[j-1]=='aligned' and st[j] in ('reversed','middle'):
                i=i11+j; b=B[i]; C['misaligned']+=1
                rep=[d for d in range(4) if mv(b,d)!=b and feeder(mv(b,d))=='aligned']
                if not rep: C['no repair move']+=1
                else:
                    C['repair exists']+=1
                    if i<len(A):
                        d=[k for k in range(4) if mv(b,k)==A[i]]
                        if d and d[0] in rep: C['live repairs']+=1
                k=next((m for m in range(j+1,len(st)) if st[m]=='aligned'),None); T.append(k-j if k is not None else 99)
                pl=[NAMES[k] for k in range(4) if i<len(A) and mv(b,k)==A[i]]
                out.write(f'{b:016x} {s}_{gi} {i} {tsum(b)} {pl[0] if pl else "?"} {"L" if r[2]=="0" else "W"} {"".join(NAMES[d] for d in rep) or "-"}\n')
    n=C['misaligned']; print(f'{tag:12s} games {len(R)} | misalignments {n} ({n/len(R):.2f} a game) | no repair move {C["no repair move"]} | repair exists {C["repair exists"]}, live plays it {C["live repairs"]} ({100*C["live repairs"]/max(C["repair exists"],1):.0f}%) | realigned within 1 move {sum(t<=1 for t in T)/n:.2f}, 5 {sum(t<=5 for t in T)/n:.2f}, never {sum(t==99 for t in T)/n:.2f}')
