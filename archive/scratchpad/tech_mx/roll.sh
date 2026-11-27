#!/bin/bash
# techniques agent A: where the record player's d8 move differs from ours, R paired rollouts of each afterstate (pass P), the whole player
# after it (runs/player.sh, CPU path), scored on surviving a tile-sum gain of 400.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_mx; R=$1; P=$2
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_FLIGHT=0 PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22lo
python3 - $R $P <<'PY'
import sys, struct, random, re
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_mx'; R=int(sys.argv[1]); P=int(sys.argv[2])
ours=[l.split() for l in open(D+'/boards.txt')]
mx=[re.findall(r'[0-9a-f]{16}', l) for l in open(D+'/mxout.txt') if re.search(r'[0-9a-f]{16} [0-9a-f]{16}', l)]
assert len(mx)==len(ours) and all(a[0]==b[3] for a,b in zip(mx,ours))
diff=[(k,ours[k][4],mx[k][1]) for k in range(len(ours)) if ours[k][4]!=mx[k][1] and mx[k][1]!='0'*16]
def sp(x, rg):
    e=[i for i in range(16) if (x>>(4*i))&15==0]; i=e[int(rg.random()*len(e))]; return x | ((1 if rg.random() < .9 else 2) << (4*i))
O=[];T=[]; idx=open(f'{D}/idx_p{P}.txt','w')
for k,o,t in diff:
    for j in range(R):
        rg=random.Random(P*1000003+k*1009+j); O.append(sp(int(o,16),rg)); rg=random.Random(P*1000003+k*1009+j); T.append(sp(int(t,16),rg)); idx.write(f"{k}\n")
w=lambda f,v: open(f,'wb').write(b''.join(struct.pack('<Q',b) for b in v))
w(f'{D}/o_p{P}.bin',O); w(f'{D}/t_p{P}.bin',T); print(len(diff),'differing boards',len(O),'games per arm')
PY
N=$(( $(stat -c %s $D/o_p$P.bin) / 8 ))
runs/player.sh $N 9 $D/o_p$P.out $D/o_p$P.bin --pstop 400 > $D/o_p$P.txt 2>&1
runs/player.sh $N 9 $D/t_p$P.out $D/t_p$P.bin --pstop 400 > $D/t_p$P.txt 2>&1
echo "pass $P done"
