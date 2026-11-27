# s3census.py: played move against the best move at depth-3 exact survival on the window boards with at most 1 empty cell
# (full_L.s3, full_W.s3). Per shortfall level: boards and games, lost against won; for the lost games also how many died within
# 3 moves of that board. Next-spawn deaths (S1 short) are counted apart, they are the deathveto's.
import collections, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
exec(open('deathgate.py').read().split("for f in")[0])
for tag in 'LW':
    last={}
    rows=[l.split() for l in open(f'full_{tag}.s3')]
    for p in rows: last[p[1]]=max(last.get(p[1],0),int(p[2]))
    C=collections.Counter(); G=collections.defaultdict(set); Dd=collections.Counter()
    for p in rows:
        q=[float(x) for x in p[6:10]]; best=float(p[11]); d=NAMES.index(p[4]); gap=best-q[d]
        if gap<=0.02: continue
        b=int(p[0],16); nd = pdie(mv(b,d))>0 and any(pdie(mv(b,j))==0 for j in legal(b) if j!=d)
        lv=('next-spawn ' if nd else 'later ')+('>=0.4' if gap>=0.4 else ('0.1-0.4' if gap>=0.1 else '0.02-0.1'))
        C[lv]+=1; G[lv].add(p[1])
        if tag=='L' and last[p[1]]-int(p[2])<3: Dd[lv]+=1
    print('==',tag)
    for k in sorted(C): print(f'   {k:22s} boards {C[k]:5d} games {len(G[k]):4d}' + (f' | boards within 3 moves of the end {Dd[k]}' if tag=='L' else ''))
