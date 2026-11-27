#!/bin/bash
# mlchk.sh (architecture agent, 2026-11-22): G2048_MAXLAM (THEORY 9.63, the error-amplifying max backup) on the CPU sites.
# Live conf of 14:37 (player_live5.conf, luck_v22u) with luck_maxlam, 30 games of entry_28672 seed 41.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live5.conf
run() { T=$1; shift; env "$@" /usr/bin/time -f "$T: %e s wall" bash runs/player.sh 30 41 $N/$T.out $M/pools/entry_28672.bin 2>&1 | grep -E "wall|failed|panicked|^luck | [0-9]"; }
run ml_fake PLAYER_BIN=$N/luck_maxlam G2048_FAKEGPU=1 G2048_MAXLAM=0.1
run ml_cpu PLAYER_BIN=$N/luck_maxlam PLAYER_FLIGHT=0 G2048_MAXLAM=0.1
cmp -s $N/ml_fake.out $N/ml_cpu.out && echo "L=0.1: stand-in and CPU path same bytes" || echo "L=0.1: stand-in and CPU path DIFFERENT"
run ml_fake0 PLAYER_BIN=$N/luck_maxlam G2048_FAKEGPU=1
run ml_ref0 PLAYER_BIN=$M/bin/luck_v22u G2048_FAKEGPU=1
cmp -s $N/ml_fake0.out $N/ml_ref0.out && echo "no L: same bytes as luck_v22u" || echo "no L: DIFFERENT from luck_v22u"
cmp -s $N/ml_fake0.out $N/ml_fake.out && echo "L=0.1 changed no move in 30 games" || echo "L=0.1 changes play: $(paste -d' ' <(awk '{print $NF}' $N/ml_fake0.out) <(awk '{print $NF}' $N/ml_fake.out) | awk '$1!=$2' | wc -l) of 30 games end differently"
