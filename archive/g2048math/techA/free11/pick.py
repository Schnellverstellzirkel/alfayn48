# pick.py (tech A 2026-11-26): 30 of the 204 base games (seeds 1 to 3, 12,000) that die in free11 (16384, 8192, 4096, no 2048),
# random seed 1126, and for each a matched won game: a won game's free11 board with the same tile sum and the same number of empty
# cells as the lost game's board 25 moves before death. Writes pick30.txt: lost_gid death_index death_sum | won_gid won_index.
import sys, random, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
G11='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f11/games11.txt'
rows=[l.split() for l in open(G11)]
lost=[r for r in rows if r[2]=='0' and r[4]=='f11']; won=[r for r in rows if r[2]=='1']
random.seed(1126); L=random.sample(lost,30)
ne=lambda b: sum(1 for i in range(16) if (b>>4*i)&15==0)
# index of won free11 boards by (sum, empty)
W=collections.defaultdict(list)
for r in won:
    s,gi=int(r[0]),int(r[1]); i11,i12=int(r[5]),int(r[6]); B,A,_=game(s,gi)
    for i in range(i11,i12): W[(tsum(B[i]),ne(B[i]))].append((s,gi,i))
out=open('pick30.txt','w'); used=set()
for r in L:
    s,gi=int(r[0]),int(r[1]); B,A,_=game(s,gi); iD=len(B)-1; i=iD-25
    key=(tsum(B[i]),ne(B[i])); cand=[c for c in W.get(key,[]) if (c[0],c[1]) not in used]
    c=random.choice(cand) if cand else None
    if c: used.add((c[0],c[1]))
    out.write(f'{s}_{gi} {iD} {tsum(B[iD])} {i} {key[0]} {key[1]} | ' + (f'{c[0]}_{c[1]} {c[2]}\n' if c else 'none\n'))
out.close(); print(open('pick30.txt').read())
