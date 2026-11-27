#!/bin/bash
# folchk2.sh (architecture agent, 2026-11-23, scheduling's addition): a gated arm (--plysum 31744:1099511627776:1) on luck_fol2, CPU, 12 games
# of entry_28672 seed 7, played in full and with --follow at LO 31744 (follow.sh, base = luck_fol2 plain). The two .out files must be equal.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_BIN=$N/luck_fol2; P=$M/pools/entry_28672.bin; A="--plysum 31744:1099511627776:1"
bash runs/player.sh 12 7 $N/fc2_full.out $P $A > /dev/null 2>&1
bash runs/sched/follow.sh 31744 12 7 $P $N/fc2_follow.out $A > /dev/null 2>&1
[ -s $N/fc2_full.out ] && cmp -s $N/fc2_full.out $N/fc2_follow.out && echo "(4) gated arm: full = --follow bytes ($(md5sum < $N/fc2_full.out | cut -c1-10))" || echo "(4) gated arm: DIFFERENT or missing"
cmp -s $N/fc2_full.out $N/fc_fol2.out && echo "(4b) note: the arm played the same as base on these 12 games" || echo "(4b) the arm differs from base, so the check is not empty"
