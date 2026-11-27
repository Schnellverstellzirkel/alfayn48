#!/bin/bash
# techniques agent A: "return to the table", paired. 150 st11k, 100 uni6x and 50 uni8q candidate boards (evenly spaced); R paired
# rollouts of the played afterstate (arm P) and of the afterstate that returns to the table (arm Q), whole player after, survive +3072. Args: R (rollouts per arm) F (board multiplier).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_fall/rr; mkdir -p $D; R=$1; rm -f $D/*.out
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_FLIGHT=0 PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22lo
python3 - $R $2 <<'PY'
import sys, struct, random
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'; D=S+'/tech_fall/rr'; R=int(sys.argv[1])
rows=[]
F=int(sys.argv[2])
for t,n in (('st11k',150*F),('uni6x',100*F),('uni8q',50*F)):
    L=[l.split() for l in open(f'{S}/tech_fall/ret_{t}.txt')]; step=len(L)/n
    rows+= [(t,)+tuple(L[int(i*step)]) for i in range(n)]
def sp(x, rg):
    e=[i for i in range(16) if (x>>(4*i))&15==0]; i=e[int(rg.random()*len(e))]; return x | ((1 if rg.random() < .9 else 2) << (4*i))
A=[];B=[]; ix=open(f'{D}/idx.txt','w')
for k,r in enumerate(rows):
    for j in range(R):
        rg=random.Random(k*1009+j); A.append(sp(int(r[2],16),rg)); rg=random.Random(k*1009+j); B.append(sp(int(r[3],16),rg)); ix.write(f"{k} {r[0]}\n")
w=lambda f,v: open(f,'wb').write(b''.join(struct.pack('<Q',b) for b in v)); w(f'{D}/P.bin',A); w(f'{D}/Q.bin',B); print(len(rows),'boards')
PY
N=$(( $(stat -c %s $D/P.bin) / 8 ))
runs/player.sh $N 9 $D/P.out $D/P.bin --pstop 3072 > $D/P.txt 2>&1
runs/player.sh $N 9 $D/Q.out $D/Q.bin --pstop 3072 > $D/Q.txt 2>&1
python3 - <<'PY'
import math, collections
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_fall/rr'
ix=[l.split() for l in open(D+'/idx.txt')]; a=[int(l.split()[0]) for l in open(D+'/P.out')]; b=[int(l.split()[0]) for l in open(D+'/Q.out')]
A=collections.defaultdict(list); B=collections.defaultdict(list); T={}
for (k,t),x,y in zip(ix,a,b): A[k].append(x); B[k].append(y); T[k]=t
m=lambda v: sum(v)/len(v)
for name,ks in (('all',list(A)),)+tuple((t,[k for k in A if T[k]==t]) for t in ('st11k','uni6x','uni8q')):
    d=[m(B[k])-m(A[k]) for k in ks]; mu=m(d); se=math.sqrt(sum((x-mu)**2 for x in d)/(len(d)-1)/len(d))
    print(f"{name}: {len(ks)} boards | played {100*m([m(A[k]) for k in ks]):.1f}% | returning {100*m([m(B[k]) for k in ks]):.1f}% | returning minus played {100*mu:+.2f} +- {100*se:.2f}")
PY
