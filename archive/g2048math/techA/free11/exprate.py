# exprate.py: on every free11 board (16384, 8192, 4096, no 2048; data's games11.txt i11 to i12, or to the end for games that die
# there) of the 12,000 base games: eligible boards (chain 16384 8192 4096 1024 on the snake path, a feeder cell after the halving
# tail), tail-exposing moves, and those with a non-exposing chain-keeping alternative; per outcome group.
import sys, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k'); sys.path.insert(0,'.')
from g import *; from snake import exposes, feats
G11='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f11/games11.txt'
C=collections.defaultdict(lambda: collections.Counter()); per=collections.defaultdict(list)
for l in open(G11):
    r=l.split(); s,gi,won,stg=int(r[0]),int(r[1]),r[2]=='1',r[4]; i11,i12=int(r[5]),int(r[6])
    if i11<0: continue
    grp='won' if won else ('lost in f11' if stg=='f11' else 'lost later')
    B,A,_=game(s,gi); hi=i12 if i12>=0 else len(A)
    n=0
    for i in range(i11,min(hi,len(A))):
        e=exposes(B[i],A[i])
        if e is None: continue
        C[grp]['eligible']+=1
        if e:
            C[grp]['exposing']+=1; n+=1
            alt=any(mv(B[i],j)!=B[i] and mv(B[i],j)!=A[i] and exposes(B[i],mv(B[i],j)) is False and (feats(mv(B[i],j)) or {}).get('chain') for j in range(4))
            C[grp]['with alternative']+=alt
    C[grp]['games']+=1; per[grp].append(n)
for g in C:
    c=C[g]; print(f'{g:12s} games {c["games"]:5d} | eligible boards {c["eligible"]:8d} | exposing moves {c["exposing"]:6d} ({100*c["exposing"]/max(c["eligible"],1):.2f}% of eligible, {c["exposing"]/c["games"]:.2f} a game) | with an alternative {c["with alternative"]}')
