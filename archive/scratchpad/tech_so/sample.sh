#!/bin/bash
# techniques agent A: the 3 arms on the gate-firing boards. FILE lines: board table_afterstate stepout_afterstate (hex). One game per board
# and arm, the same spawn stream per board across arms (luck seed 9, game g), to a tile-sum gain of 400.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_so; F=$1
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_FLIGHT=0 PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22lo
python3 - "$F" <<'PY'
import sys, struct, random
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
L=[l.split() for l in open(sys.argv[1]) if len(l.split()) >= 3][:300]
def sp(x, r):
    e=[i for i in range(16) if (x>>(4*i))&15==0]; i=e[int(r[0]*len(e))]; return x | ((1 if r[1] < .9 else 2) << (4*i))
for col, name in ((1, 'a'), (2, 'bc')):
    out=[]
    for k, l in enumerate(L):
        rg=random.Random(k); r=(rg.random(), rg.random()); out.append(sp(int(l[col],16), r))
    open(f'{S}/tech_so/samp_{name}.bin','wb').write(b''.join(struct.pack('<Q',b) for b in out))
print(len(L), 'boards')
PY
N=$(python3 -c "import os; print(os.path.getsize('$D/samp_a.bin')//8)")
runs/player.sh $N 9 $D/samp_a.out $D/samp_a.bin --pstop 400 > $D/samp_a.txt 2>&1
runs/player.sh $N 9 $D/samp_b.out $D/samp_bc.bin --pstop 400 > $D/samp_b.txt 2>&1
runs/player.sh $N 9 $D/samp_c.out $D/samp_bc.bin --pstop 400 --layoff 0:1000000 > $D/samp_c.txt 2>&1
for x in a b c; do echo "arm $x: $(awk '{w+=$1} END{print w"/"NR}' $D/samp_$x.out)"; done
echo "c against a:"; python3 runs/luckfit.py $D/samp_c.out $D/samp_a.out --pair 2>&1 | tail -1
echo "b against a:"; python3 runs/luckfit.py $D/samp_b.out $D/samp_a.out --pair 2>&1 | tail -1
