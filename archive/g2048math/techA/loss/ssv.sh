#!/bin/bash
# techA/loss/ssv.sh DIR SEED: live-player value of the clear against the keep on the boards in DIR (from ssmake.py), K paired
# games each (--pafter, same seed), then a grouped read by stage and by whether the clear steps the top tile out.
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_MASKKEEP G2048_WALLVETO
T=/mnt/steamlibrary/g2048math/techA; D=$1; export PLAYER_BIN=$T/luck_t3w2 PLAYER_CONF=$T/surv/flight.conf ASP_FLIGHT=128
G=$(( $(stat -c %s $D/pool_clear.bin) / 8 ))
for a in clear keep; do bash runs/player.sh $G $2 $D/out_$a.out $D/pool_$a.bin --pafter > /dev/null 2>&1; done
python3 - $D <<'P'
import numpy as np, sys
D=sys.argv[1]; B=[l.split() for l in open(f'{D}/boards.txt')]
C=np.array([l.startswith('1') for l in open(f'{D}/out_clear.out')],float); Kp=np.array([l.startswith('1') for l in open(f'{D}/out_keep.out')],float); K=len(C)//len(B)
d=(C-Kp).reshape(len(B),K); m=d.mean(1)
for lab,sel in (("all",[True]*len(B)),("clear steps the top tile out",[b[9]=='1' for b in B]),("clear leaves the top tile",[b[9]=='0' for b in B]),
                ("stage 2 (16384, sum < 31744)",[b[3]=='2' for b in B]),("stage 3 (sum >= 31744)",[b[3]=='3' for b in B]),
                ("won games",[b[2]=='1' for b in B]),("lost games",[b[2]=='0' for b in B])):
    s=np.array(sel)
    if s.sum()==0: continue
    x=d[s].ravel(); print(f"{lab}: {s.sum()} boards, clear minus keep {x.mean():+.4f} +- {x.std(ddof=1)/np.sqrt(len(x)):.4f}")
o=np.argsort(-m)
print("boards where the clear gains most:"); [print("  ",' '.join(B[j]), f"{m[j]:+.3f}") for j in o[:12]]
print("boards where the keep gains most:"); [print("  ",' '.join(B[j]), f"{m[j]:+.3f}") for j in o[-8:]]
P
