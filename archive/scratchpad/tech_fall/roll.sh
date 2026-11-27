#!/bin/bash
# techniques agent A: the 256-build boards where a layer's move had the largest fall of a lost game and the search's best keeps the chain.
# R paired rollouts of the layer's afterstate (arm L) and of the search's best afterstate (arm S), the whole player after, to the 32768 or death.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_fall/ro; mkdir -p $D; R=$1; P=$2
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_FLIGHT=0 PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22lo
python3 - $R $P <<'PY'
import sys, struct, random
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'; D=S+'/tech_fall/ro'; R=int(sys.argv[1]); P=int(sys.argv[2])
def ex(b): return [(b>>(4*i))&15 for i in range(16)]
L=[l.split() for l in open(S+'/tech_fall/layer256.txt')]
keep=[l for l in L if not any(ex(int(l[4],16))[i]!=ex(int(l[2],16))[i] and ex(int(l[2],16))[i]>=11 for i in range(16))]
def sp(x, rg):
    e=[i for i in range(16) if (x>>(4*i))&15==0]; i=e[int(rg.random()*len(e))]; return x | ((1 if rg.random() < .9 else 2) << (4*i))
A=[];B=[];ix=open(f'{D}/idx_p{P}.txt','w')
for k,l in enumerate(keep):
    for j in range(R):
        rg=random.Random(P*1000003+k*1009+j); A.append(sp(int(l[3],16),rg)); rg=random.Random(P*1000003+k*1009+j); B.append(sp(int(l[4],16),rg)); ix.write(f"{k}\n")
w=lambda f,v: open(f,'wb').write(b''.join(struct.pack('<Q',b) for b in v))
w(f'{D}/L_p{P}.bin',A); w(f'{D}/S_p{P}.bin',B); print(len(keep),'boards',len(A),'games per arm')
PY
N=$(( $(stat -c %s $D/L_p$P.bin) / 8 ))
runs/player.sh $N 9 $D/L_p$P.out $D/L_p$P.bin > $D/L_p$P.txt 2>&1
runs/player.sh $N 9 $D/S_p$P.out $D/S_p$P.bin > $D/S_p$P.txt 2>&1
python3 - $P <<'PY'
import sys, math, collections
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_fall/ro'; P=sys.argv[1]
ix=[int(l) for l in open(f'{D}/idx_p{P}.txt')]; a=[int(l.split()[0]) for l in open(f'{D}/L_p{P}.out')]; b=[int(l.split()[0]) for l in open(f'{D}/S_p{P}.out')]
A=collections.defaultdict(list); B=collections.defaultdict(list)
for k,x,y in zip(ix,a,b): A[k].append(x); B[k].append(y)
m=lambda v: sum(v)/len(v); d=[m(B[k])-m(A[k]) for k in A]; mu=m(d); se=math.sqrt(sum((x-mu)**2 for x in d)/(len(d)-1)/len(d))
print(f"{len(d)} boards: layer's move {100*m([m(A[k]) for k in A]):.1f}% | search's move {100*m([m(B[k]) for k in A]):.1f}% | search minus layer {100*mu:+.2f} +- {100*se:.2f}")
PY
