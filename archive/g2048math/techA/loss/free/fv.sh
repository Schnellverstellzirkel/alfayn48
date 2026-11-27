#!/bin/bash
# techA/loss/free/fv.sh DIR SEED: live value of the free-model move (moves a wall) against our played move (keeps them), paired games
# (boards.txt from mkpool.py: j set game won left sum empty board played alt cls freegain; pool_alt.bin, pool_played.bin, K copies each).
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_MASKKEEP G2048_WALLVETO G2048_STEPCLEAR
T=/mnt/steamlibrary/g2048math/techA; D=$1; export PLAYER_BIN=$T/luck_t3w2 PLAYER_CONF=$T/surv/flight.conf ASP_FLIGHT=128
G=$(( $(stat -c %s $D/pool_alt.bin) / 8 ))
for a in alt played; do bash runs/player.sh $G $2 $D/out_$a.out $D/pool_$a.bin --pafter > $D/out_$a.log 2>&1; done
python3 - $D <<'P' > $D/q.txt
import numpy as np, sys
D=sys.argv[1]; B=[l.split() for l in open(f'{D}/boards.txt')]
A=np.array([l.startswith('1') for l in open(f'{D}/out_alt.out')],float); Pp=np.array([l.startswith('1') for l in open(f'{D}/out_played.out')],float); K=len(A)//len(B)
d=(A-Pp).reshape(len(B),K); m=d.mean(1)
print(f"free move wins {A.mean():.4f}, played {Pp.mean():.4f}, K {K}")
for lab,sel in (("all",[True]*len(B)),("won games",[b[3]=='1' for b in B]),("lost, 3+ moves before death",[b[3]=='0' and int(b[4])>2 for b in B]),
                ("lost, 2 or fewer moves before death",[b[3]=='0' and int(b[4])<=2 for b in B]),("top",[b[10]=='top' for b in B]),("tail",[b[10]=='tail' for b in B]),
                ("free gain >= 0.1",[float(b[11])>=0.1 for b in B]),("free gain < 0.1",[float(b[11])<0.1 for b in B])):
    s=np.array(sel)
    if s.sum()==0: continue
    x=d[s].ravel(); print(f"{lab}: {s.sum()} boards, free minus played {x.mean():+.4f} +- {x.std(ddof=1)/np.sqrt(len(x)):.4f}; boards where free wins by 0.05+: {(m[s]>=0.05).sum()}")
o=np.argsort(-m)
print("boards where the free move gains most:"); [print("  ",' '.join(B[j]), f"{m[j]:+.3f}") for j in o[:15]]
print("boards where our move gains most:"); [print("  ",' '.join(B[j]), f"{m[j]:+.3f}") for j in o[-8:]]
print("free gains most")
P
