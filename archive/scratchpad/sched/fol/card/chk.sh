#!/bin/bash
# --follow on the card, from an empty board (scheduling agent 2026-11-23): A = live player with its trace, B = A + one ply
# from tile sum 31744, full and --follow under 31744. Same bytes = the card path is exact; times = the multiplier from empty.
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sched/fol/card
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_fol
G=${1:-200}; S=${2:-903}; X="--plysum 31744:1099511627776:1"
t() { local t0=$(date +%s.%N); "$@" > /dev/null 2>&1; echo "$(echo "$(date +%s.%N) - $t0" | bc)"; }
ta=$(t bash runs/player.sh $G $S $D/A.out "" --trace $D/A.tr --tracex); echo "A $ta s"
tb=$(t bash runs/player.sh $G $S $D/B.out "" $X); echo "B full $tb s"
tf=$(t bash runs/player.sh $G $S $D/F.out "" $X --follow $D/A.tr:$D/A.out:31744); echo "B follow $tf s"
cmp $D/B.out $D/F.out && echo "B full and B follow: same bytes"
grep -h "follow" $D/F.log; for f in A B F; do tail -1 $D/$f.log | cut -c1-220; done
