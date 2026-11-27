# mkinv.py: the inverse cross-play. Our player (fv.sh: luck_t3w2 + flight.conf) from the record's 30720 arrivals (alt: all 296, rerd
# 24 + reree 272, mostly 2x2 squares) and from 296 of our own r4 arrivals drawn at random (played, all rows), K 16 each.
# boards.txt (fv.sh layout): j set recsrc recwon left sum empty recgeom ourboard recboard ourgeom 0.
import numpy as np
K=16; A=[l.split() for l in open('arr.txt')]
rec=[x for x in A if x[0]!='ours']; ours=[x for x in A if x[0]=='ours']
rng=np.random.default_rng(1125); pick=[ours[i] for i in rng.choice(len(ours),len(rec),replace=False)]
with open('inv/boards.txt','w') as f:
    for j,(r,o) in enumerate(zip(rec,pick)):
        f.write(f"{j} {r[0]} {r[1]} {r[2]} 9 {r[8]} {r[10]} {r[4]} {o[11]} {r[11]} {o[4]} 0\n")
np.repeat(np.array([int(r[11],16) for r in rec],dtype='<u8'),K).tofile('inv/pool_alt.bin')
np.repeat(np.array([int(o[11],16) for o in pick],dtype='<u8'),K).tofile('inv/pool_played.bin')
print(len(rec),'record arrivals,',len(pick),'of ours, K',K, '; our sample source win', np.mean([int(o[2]) for o in pick]))
