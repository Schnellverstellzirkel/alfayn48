#!/bin/bash
# techniques agent A, 2026-11-21: three arms on the 291 gate-firing boards of --cornerum (cornerum_fired.txt). R paired rollouts per arm per
# board (pass P uses its own spawn draws), score = survive a tile-sum gain of 400. (a) the table's afterstate, then the whole player;
# (b) the step-out afterstate, then the whole player; (c) the step-out afterstate, then --layoff from its tile sum to the end of its build.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_so/a3; mkdir -p $D; R=$1; P=$2
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_FLIGHT=0 PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22lo
python3 - $R $P <<'PY'
import sys, struct, random, collections
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'; D=S+'/tech_so/a3'; R=int(sys.argv[1]); P=int(sys.argv[2])
L=[l.split() for l in open(S+'/cornerum_fired.txt') if len(l.split())>=3]
ENT=[16384,24576,28672,30720,31744,32256,32512,32640,32768]
def ts(b): return sum(1<<((b>>(4*i))&15) for i in range(16) if (b>>(4*i))&15)
def sp(x, rg):
    e=[i for i in range(16) if (x>>(4*i))&15==0]; i=e[int(rg.random()*len(e))]; return x | ((1 if rg.random() < .9 else 2) << (4*i))
A=[];B=[];G=collections.defaultdict(list); idx=open(f'{D}/idx_p{P}.txt','w')
for k,l in enumerate(L):
    ta=int(l[1],16); tb=int(l[2],16); s=ts(int(l[0],16)); band=max(j for j in range(8) if ENT[j]<=s)
    for j in range(R):
        rg=random.Random(P*1000003+k*1009+j); A.append(sp(ta,rg)); rg=random.Random(P*1000003+k*1009+j); x=sp(tb,rg); B.append(x); G[band].append(x)
        idx.write(f"{k} {band}\n")
w=lambda f,v: open(f,'wb').write(b''.join(struct.pack('<Q',b) for b in v))
w(f'{D}/a_p{P}.bin',A); w(f'{D}/b_p{P}.bin',B)
for band,v in G.items(): w(f'{D}/c{band}_p{P}.bin',v)
open(f'{D}/bands_p{P}.txt','w').write(" ".join(f"{band}:{len(v)}:{ENT[band]}:{ENT[band+1]}" for band,v in sorted(G.items())))
print(len(L),'boards',len(A),'games per arm')
PY
N=$(( $(stat -c %s $D/a_p$P.bin) / 8 ))
runs/player.sh $N 9 $D/a_p$P.out $D/a_p$P.bin --pstop 400 > $D/a_p$P.txt 2>&1
runs/player.sh $N 9 $D/b_p$P.out $D/b_p$P.bin --pstop 400 > $D/b_p$P.txt 2>&1
for e in $(cat $D/bands_p$P.txt); do IFS=: read band n lo hi <<< "$e"
  runs/player.sh $n 9 $D/c${band}_p$P.out $D/c${band}_p$P.bin --pstop 400 --layoff $lo:$hi > $D/c${band}_p$P.txt 2>&1; done
echo "pass $P done"
