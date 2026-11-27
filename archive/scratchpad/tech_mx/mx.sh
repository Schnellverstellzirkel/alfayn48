#!/bin/bash
# techniques agent A 2026-11-22: plan against play at 30720. macroxue's player (2048b.v7, MX_START) at d4 from our row boards and from its
# own block boards; our player (frozen conf) from the same two pools. Two passes of each pool.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_mx; R=/mnt/steamlibrary/g2048math/macroxue/run
export MX_NOSAVE=1
for P in ours2 theirs2; do N=$(( $(stat -c %s $D/$P.bin) / 8 ))
  ( cd $R && MX_START=$D/$P.bin ../bin/2048b.v7 -d4 -R15 -i$N -t $D/mx_$P.tr 61001 > $D/mx_$P.out 2> $D/mx_$P.err ) ; done
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_tbf PLAYER_CONF=$S/tech_frozen_0113.conf
for P in ours2 theirs2; do N=$(( $(stat -c %s $D/$P.bin) / 8 )); $S/tech_player.sh $N 61 $D/us_$P.out $D/$P.bin > $D/us_$P.txt 2>&1; done
python3 - <<'PY'
import numpy as np
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_mx/'
for P in ('ours2','theirs2'):
    d=np.fromfile(D+f'mx_{P}.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
    w=[int((((d[a:e]>>sh[:,None]).T)&np.uint64(15)).max()>=15) for a,e in zip(st,z) if e>a]
    print(f"macroxue d4 from {P[:-1]} boards: {len(w)} games, won {100*np.mean(w):.2f}% +- {100*np.std(w)/np.sqrt(len(w)):.2f}")
PY
for P in ours2 theirs2; do echo "our player from ${P%2} boards: $(tail -1 $D/us_$P.txt)"; done
