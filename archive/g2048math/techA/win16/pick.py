# pick.py (tech A 2026-11-26): the live player's games lost between 16384 and 31743 (a 16384 made, the game ends under tile sum 31744
# without a 32768), and won games, from the 12,000 base games (live conf a81d905e0877, empty board, seeds 1 to 3).
# Writes games.txt: seed game won final_sum k16384 nmoves, and pick200.txt: 200 lost and 200 won (random, seed 26).
import numpy as np, random
sh=np.arange(16,dtype=np.uint64)*np.uint64(4); rows=[]
for seed in (1,2,3):
    f=f'/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_{seed}'
    d=np.fromfile(f+'.tr','<u8'); won=[l.startswith('1') for l in open(f+'.out')]
    z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for gi,(a,e) in enumerate(zip(st,z)):
        B=d[a:e:2]; c=((B[:,None]>>sh)&np.uint64(15)).astype(np.int64); mx=c.max(1)
        k=np.flatnonzero(mx>=14); s=int(np.where(c[-1]>0,1<<c[-1],0).sum())
        rows.append((seed,gi,int(won[gi]),s,int(k[0]) if len(k) else -1,len(B)))
    del d
open('games.txt','w').write(''.join(' '.join(map(str,r))+'\n' for r in rows))
lost=[r for r in rows if r[2]==0 and r[4]>=0 and r[3]<31744]; wonr=[r for r in rows if r[2]==1]
print(len(rows),'games;',sum(r[4]>=0 for r in rows),'made a 16384;',len(lost),'lost between 16384 and 31743;',len(wonr),'won;',sum(1 for r in rows if r[2]==0 and r[3]>=31744),'lost from 31744')
import collections; print('lost final sums by 2048:',sorted(collections.Counter(r[3]//2048*2048 for r in lost).items()))
random.seed(26); L=random.sample(lost,200); W=random.sample(wonr,200)
open('pick200.txt','w').write(''.join(f'L {r[0]} {r[1]} {r[3]}\n' for r in L)+''.join(f'W {r[0]} {r[1]} {r[3]}\n' for r in W))
