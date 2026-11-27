#!/bin/bash
# architecture agent 2026-11-25: byte checks of luck_v36c (G2048_BLIST=I:live; repo luck.rs 52839a24 with another agent's tie-break
# code, off unless asked) and the card time of the live board-list mode on 100,000 boards of data's pool0_000
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; B=$A/luck_v36c
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST
PLAYER_BIN=$B bash runs/player.sh 64 81 $A/k36_live.out "" | tail -1
cmp $A/k_live_v26.out $A/k36_live.out && echo "chk36: live, same out as luck_v26"
G2048_MSTORE=$A/u8m_Call.cs:1 G2048_BLIST=3 PLAYER_BIN=$B runs/player.sh 600 20261125 $A/k36_bl600.out $A/bl600.bin > /dev/null
grep '^blist' $A/k36_bl600.log | sort -k2,2n > $A/k36_bl600.txt; cmp <(cut -d' ' -f1-8 $A/k33_bl600.txt) <(cut -d' ' -f1-8 $A/k36_bl600.txt) && echo "chk36: bl600 with BLIST=3, the same lines as luck_v33c"
for m in 3:live 0; do G2048_BLIST=$m PLAYER_BIN=$B runs/player.sh 600 20261125 $A/k36_bl_${m%%:*}.out $A/bl600.bin > /dev/null; grep '^blist' $A/k36_bl_${m%%:*}.log | sort -k2,2n > $A/k36_bl_${m%%:*}.txt; done
python3 - $A/k36_bl_3.txt $A/k36_bl_0.txt <<'PY'
import sys
def rd(f): return {l.split()[2]: l.split() for l in open(f)}
L, Z = rd(sys.argv[1]), rd(sys.argv[2])
ts = lambda b: sum(1 << ((int(b, 16) >> (4 * i)) & 15) for i in range(16) if (int(b, 16) >> (4 * i)) & 15)
low = [b for b in L if ts(b) < 32640 and b in Z and L[b][3] != '9' and Z[b][3] != '9']
print(f"chk36: BLIST=3:live against BLIST=0 (sq8y idle under 32640) on {len(low)} boards: the same move on {sum(L[b][3] == Z[b][3] for b in low)}, the same source and table on {sum(L[b][6:8] == Z[b][6:8] for b in low)}")
PY
ln -sf /dev/null $A/pi/t100k.out; t0=$(date +%s)
G2048_BLIST=3:live PLAYER_BIN=$B runs/player.sh 100000 20261125 $A/pi/t100k.out $A/pi/t100k.bin > /dev/null 2>&1; t1=$(date +%s)
grep '^blist' $A/pi/t100k.log > $A/pi/t100k.txt; echo "chk36: 100,000 boards of pool0_000 in $((t1 - t0)) s: $(wc -l < $A/pi/t100k.txt) lines, $(awk '$4==9' $A/pi/t100k.txt | wc -l) without a move | $(grep -h 'luck | memory' $A/pi/t100k.log | cut -c15-70)"
echo "chk36 end $(date +%H:%M)"
