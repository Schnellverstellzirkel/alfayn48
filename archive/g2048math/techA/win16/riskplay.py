# riskplay.py: on every window board with at most 1 empty cell (full_L, full_W), the played move's next-spawn death p and whether a
# never-dying legal move existed. Counts per death level, lost against won games (no chooser: the false-fire rate of a gate at that level).
import collections, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
exec(open('deathgate.py').read().split("for f in")[0])
for tag in 'LW':
    C=collections.Counter(); G=collections.defaultdict(set); n=0; games=set()
    for l in open(f'full_{tag}.txt'):
        p=l.split(); b=int(p[0],16); pl=p[4]; d=NAMES.index(pl); n+=1; games.add(p[1])
        pd=pdie(mv(b,d))
        if pd==0: continue
        if any(j!=d and pdie(mv(b,j))==0 for j in legal(b)):
            lv='>=0.5' if pd>=0.5 else ('0.1-0.5' if pd>=0.1 else '<0.1')
            C[lv]+=1; G[lv].add(p[1])
    print(tag, len(games),'games', n,'boards:', {k:(C[k],len(G[k])) for k in sorted(C)}, '(boards, games)')
