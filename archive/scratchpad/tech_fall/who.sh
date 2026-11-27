#!/bin/bash
# which layer chose the move on the 453 layer-decided largest falls of the 256 build: first move of the whole player with one layer left out
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_fall/rp
cd /home/amipo/workspace/Glass-of-water/g2048
python3 -c "
import struct; L=[l.split() for l in open('$S/tech_fall/layer256.txt')]
open('$D/pool.bin','wb').write(b''.join(struct.pack('<Q',int(l[2],16)) for l in L))"
N=$(( $(stat -c %s $D/pool.bin) / 8 ))
export PLAYER_FLIGHT=0 PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22lo
for arm in full env frames tables; do
  case $arm in full) DROP="";; env) DROP="env";; frames) DROP="frames";; tables) DROP="sq8y uni8q st11k uni6x st13c st12i rel_st11j";; esac
  PLAYER_DROP="$DROP" runs/player.sh $N 5 $D/$arm.out $D/pool.bin --pstop 1 --trace $D/$arm.tr --tracex > $D/$arm.txt 2>&1
done
python3 - <<'PY'
import numpy as np, collections
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_fall/rp'
L=[l.split() for l in open(D+'/../layer256.txt')]
def first(arm):
    d=np.fromfile(f'{D}/{arm}.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; return [int(d[a+1]) for a in st]
F={a: first(a) for a in ('full','env','frames','tables')}
C=collections.Counter()
for i,l in enumerate(L):
    played=int(l[3],16); full=F['full'][i]
    if full!=played: C['the player now plays another move']+=1; continue
    who=[a for a in ('env','frames','tables') if F[a][i]!=played]
    C['changed when left out: '+(','.join(who) if who else 'none (the search alone plays it too)')]+=1
for k,v in C.most_common(): print(f"  {v:4d}  {k}")
PY
