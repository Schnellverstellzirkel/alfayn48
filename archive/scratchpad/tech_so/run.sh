#!/bin/bash
# techniques agent A: which layer refuses the corner step-out on deaths 5, 14 and 3. First move of the whole player from each board, one layer left out at a time.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_so
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_FLIGHT=0 PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22lo
arm() { name=$1; shift; PLAYER_DROP="$DROP" runs/player.sh 3 5 $D/$name.out $S/tech_so3.bin --pstop 1 --trace $D/$name.tr --tracex "$@" > $D/$name.log 2>&1
  python3 -c "
import numpy as np; d=np.fromfile('$D/$name.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
P=[l.split() for l in open('$S/tech_so3.txt')]
print('$name', ' | '.join(f'death {p[0]}: '+('played' if int(d[a+1])==int(p[2],16) else 'OTHER %016x'%int(d[a+1])) for p,a in zip(P,st)))"; }
DROP="" arm full
DROP="env" arm noenv
DROP="tbx" arm notbx
DROP="frames" arm noframes
DROP="sq8y uni8q st11k uni6x st13c st12i rel_st11j" arm notables
DROP="" arm layoff --layoff 0:1000000
for t in sq8y uni8q st11k uni6x st13c st12i rel_st11j; do DROP="$t" arm no_$t; done
