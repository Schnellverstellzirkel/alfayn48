#!/bin/bash
# architecture agent 2026-11-24: rerun the base chunk that panicked at 19:41:45 (c_a81d905e0877_empty_4000_1, chunk 13: 256 games
# from empty, seed 1, --first 3328, runs/sched/player_f512.conf = FLIGHT 512, LEV 984), first on luck_v25, then at once on the
# diagnostic client (clean exit with the card error, allocations wait for room). Both must give the same bytes if both run.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=runs/sched/player_f512.conf; unset PLAYER_DROP
for arm in v25 diag; do B=$M/bin/luck_v25; [ $arm = diag ] && B=$A/luck_cs2
  echo "== $arm start $(date +%H:%M:%S)"; PLAYER_BIN=$B bash runs/player.sh 256 1 $A/c13_$arm.out "" --first 3328 --trace $A/c13_$arm.tr --tracex | tail -1; echo "exit ${PIPESTATUS[0]} at $(date +%H:%M:%S)"
  grep -h "panicked\|RecvError\|gpu server stopped\|card server thread\|cuda:" $A/c13_$arm.log | head -5; done
cmp $A/c13_v25.out $A/c13_diag.out && cmp $A/c13_v25.tr $A/c13_diag.tr && echo "same bytes (out and trace)"
rm -f "${A:?}/c13_v25.tr" "${A:?}/c13_diag.tr"
