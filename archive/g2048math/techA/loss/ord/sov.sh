#!/bin/bash
# techA/loss/ord/sov.sh DIR SEED: live value of the wall-keeping alternative against our played 2048 step-off on the boards of DIR
# (boards.txt from stepoff.txt: j game won k sum board played alt altmove; pool_alt.bin, pool_played.bin, K copies each), paired games.
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_MASKKEEP G2048_WALLVETO G2048_STEPCLEAR
T=/mnt/steamlibrary/g2048math/techA; D=$1; export PLAYER_BIN=$T/luck_t3w2 PLAYER_CONF=$T/surv/flight.conf ASP_FLIGHT=128
G=$(( $(stat -c %s $D/pool_alt.bin) / 8 ))
for a in alt played; do bash runs/player.sh $G $2 $D/out_$a.out $D/pool_$a.bin --pafter > /dev/null 2>&1; done
python3 - $D <<'P'
import numpy as np, sys
D=sys.argv[1]; B=[l.split() for l in open(f'{D}/boards.txt')]
A=np.array([l.startswith('1') for l in open(f'{D}/out_alt.out')],float); Pp=np.array([l.startswith('1') for l in open(f'{D}/out_played.out')],float); K=len(A)//len(B)
d=(A-Pp).reshape(len(B),K); m=d.mean(1)
print(f"alt wins {A.mean():.4f}, played {Pp.mean():.4f}")
for lab,sel in (("all",[True]*len(B)),("alt U",[b[8]=='U' for b in B]),("alt L",[b[8]=='L' for b in B]),("alt R",[b[8]=='R' for b in B]),
                ("won games",[b[2]=='1' for b in B]),("lost games",[b[2]=='0' for b in B]),("sum < 32512",[int(b[4])<32512 for b in B]),("sum >= 32512",[int(b[4])>=32512 for b in B])):
    s=np.array(sel)
    if s.sum()==0: continue
    x=d[s].ravel(); print(f"{lab}: {s.sum()} boards, alt minus played {x.mean():+.4f} +- {x.std(ddof=1)/np.sqrt(len(x)):.4f}")
o=np.argsort(-m)
print("boards where the alternative gains most:"); [print("  ",' '.join(B[j]), f"{m[j]:+.3f}") for j in o[:15]]
print("boards where the step-off gains most:"); [print("  ",' '.join(B[j]), f"{m[j]:+.3f}") for j in o[-8:]]
P
