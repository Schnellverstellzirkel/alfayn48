#!/bin/bash
# techA/loss/lv.sh: live-player value of the lift against the wall-keeping merge on 200 sampled veto boards (100 where the lift moves
# the 16384, 100 where it moves another chain tile), K 96 paired games each (--pafter, same seed), then a grouped read.
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_MASKKEEP G2048_WALLVETO
T=/mnt/steamlibrary/g2048math/techA; D=$T/loss/lv; export PLAYER_BIN=$T/luck_t3w2 PLAYER_CONF=$T/surv/flight.conf ASP_FLIGHT=128
G=$(( $(stat -c %s $D/pool_lift.bin) / 8 ))
for a in lift keep; do bash runs/player.sh $G 71 $D/out_$a.out $D/pool_$a.bin --pafter > /dev/null 2>&1; done
python3 - <<'P'
import numpy as np
D='/mnt/steamlibrary/g2048math/techA/loss/lv'; B=[l.split() for l in open(f'{D}/boards.txt')]
L=np.array([l.startswith('1') for l in open(f'{D}/out_lift.out')],float); Kp=np.array([l.startswith('1') for l in open(f'{D}/out_keep.out')],float); K=len(L)//len(B)
d=(L-Kp).reshape(len(B),K); m=d.mean(1)
for lab,sel in (("all",[True]*len(B)),("lift moves the 16384",[b[6]=='1' for b in B]),("lift moves another chain tile",[b[6]=='0' for b in B]),("lift adds an equal pair",[int(b[7])>0 for b in B]),("no added pair",[int(b[7])<=0 for b in B])):
    s=np.array(sel); x=d[s].ravel(); print(f"{lab}: {s.sum()} boards, lift minus keep {x.mean():+.4f} +- {x.std(ddof=1)/np.sqrt(len(x)):.4f}")
o=np.argsort(-m)
print("boards where the lift gains most:"); [print("  ",' '.join(B[j]), f"{m[j]:+.3f}") for j in o[:12]]
print("boards where the keep gains most:"); [print("  ",' '.join(B[j]), f"{m[j]:+.3f}") for j in o[-6:]]
P
