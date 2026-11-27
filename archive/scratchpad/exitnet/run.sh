#!/bin/bash
# networks agent 2026-11-22: search alone (A's exit settings) on the 2,688 exit boards with NET, private load, base ply 4 (the
# player's decision) and base ply 3 (the shallow side), both with --plyempty 0:6,1:6,2:5 --cprob 0.05
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; n=$1
for p in 4 3; do
G2048_NETSHARE=0 $S/tech_env.sh /mnt/steamlibrary/g2048math/bin/luck_v22u /mnt/steamlibrary/g2048math/nets/$n.bin 8x6 1 1 $p --score $S/tech_exit/boards.txt --scorecut --plyempty 0:6,1:6,2:5 --cprob 0.05 > $S/exitnet/${n}_p$p.out 2> $S/exitnet/${n}_p$p.err
done
