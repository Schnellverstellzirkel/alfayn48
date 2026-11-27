#!/bin/bash
# ${A} screen (networks agent 2026-11-23): 200 games from an empty board, seed 35001, the frozen g1h headline conf, only PLAYER_NET
# changed; base = the first 200 games of the headline's g1h_35001.out (the same seed and conf). Bar: base minus 16 games. Traced for
# the 2x2 block share at the 16384 arrival.
A=${1:-blk0b}; cd /home/amipo/workspace/Glass-of-water/g2048
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
env G2048_HUGE=0 G2048_NETSHARE=0 PLAYER_CONF=$D/hl/conf_g1h.conf PLAYER_NET=$D/blk0/${A}_f94.bin bash runs/player.sh 200 35001 $D/blk0/s_${A}.out "" --trace $D/blk0/s_${A}.tr --tracex > $D/blk0/s_${A}.plog 2>&1
bw=$(head -200 $D/hl/g1h_35001.out | awk '{s+=$1} END {print s}'); aw=$(awk '{s+=$1} END {print s}' $D/blk0/s_${A}.out)
echo "screen ${A}: $aw of $(wc -l < $D/blk0/s_${A}.out) won against $bw for the live player (bar $((bw - 16)))"
python3 - $D/blk0/s_${A}.tr $D/blk0/s_${A}.out <<'PY'
import sys, numpy as np
CORN=[(0,1,4,5),(2,3,6,7),(8,9,12,13),(10,11,14,15)]
w=np.fromfile(sys.argv[1],dtype=np.uint64); z=np.flatnonzero(w==0); st=np.concatenate([[0],z[:-1]+1])
def ex(b): return [int((b>>(4*i))&15) for i in range(16)]
def blk(e):
    top=sorted(e,reverse=True)[:4]; return any(sorted([e[i] for i in c],reverse=True)==top for c in CORN)
arr=0; hit=0; ends=[]
for s,e in zip(st,z):
    g=w[s:e:2]; ts=None
    for b in g:
        x=ex(int(b)); t=sum(1<<v for v in x if v)
        if t>=16384 and ts is None: ts=t; arr+=1; hit+=blk(x)
    last=ex(int(g[-1])); ends.append(sum(1<<v for v in last if v))
ends=np.array(ends)
print(f"block share at the 16384 arrival: {hit} of {arr} games ({100*hit/max(arr,1):.1f}%); games ending below 16384: {(ends<16384).sum()}, 16384-24576: {((ends>=16384)&(ends<24576)).sum()}, 24576-32768: {((ends>=24576)&(ends<32768)).sum()}")
PY
