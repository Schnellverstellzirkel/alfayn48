#!/bin/bash
# architecture agent 2026-11-25: exactness test of G2048_BLIST=3 (luck_cs15) on 600 uni6x miss boards of the two-store play arm: the setup of
# that arm (u8m_Call at table 1), table 3 off, one move a board; INSET against the msplay line (bl600_expect.txt: I BOARD MASK INSET GAME MOVE SUM)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_MSCHECK G2048_MSMISS
t0=$(date +%s); G2048_MSTORE=$A/u8m_Call.cs:1 G2048_BLIST=3 PLAYER_BIN=$A/luck_cs15 runs/player.sh 600 20261125 $A/bl600.out $A/bl600.bin > /dev/null || { echo "bl600 FAILED"; tail -3 $A/bl600.log; exit 3; }
echo "bl600: $(( $(date +%s) - t0 )) s, $(grep -c '^blist' $A/bl600.log) blist lines | $(grep -h 'luck | memory' $A/bl600.log | cut -c15-70)"
grep '^blist' $A/bl600.log | sort -k2,2n > $A/bl600_got.txt
python3 - "$A" <<'PY'
import sys, collections; A = sys.argv[1]
E = {int(l.split()[0]): l.split() for l in open(f"{A}/bl600_expect.txt")}; G = {int(l.split()[1]): l.split() for l in open(f"{A}/bl600_got.txt")}
same = sum(1 for i in E if i in G and G[i][2] == E[i][1] and G[i][4] == E[i][2] and G[i][5] == E[i][3]); src = collections.Counter(G[i][6] for i in G)
print(f"bl600: {len(G)} of {len(E)} boards answered, board and mask equal and INSET equal on {same}; INSET 1 {sum(G[i][5] == '1' for i in G)}; sources {dict(src)}")
for i in sorted(E):
    if i not in G or G[i][5] != E[i][3] or G[i][4] != E[i][2]: print("  differs:", E[i], G.get(i))
PY
