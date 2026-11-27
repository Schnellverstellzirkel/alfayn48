#!/bin/bash
# deadchk.sh (architecture agent, 2026-11-22): G2048_DEADV (a dead board inside the search worth -C) on the CPU sites. The live
# player (player_live3.conf) with luck_deadk, 30 games of entry_28672 seed 41, C = 1e5: the flight with the CPU stand-in for the
# card (G2048_FAKEGPU=1) against the CPU path (PLAYER_FLIGHT=0); then the stand-in with no C against luck_dropin1 with no setting
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live3.conf
run() { T=$1; shift; env "$@" /usr/bin/time -f "$T: %e s wall" bash runs/player.sh 30 41 $N/$T.out $M/pools/entry_28672.bin 2>&1 | grep -E "wall|failed|panicked|^luck | [0-9]"; }
run dk_fake PLAYER_BIN=$N/luck_deadk G2048_FAKEGPU=1 G2048_DEADV=1e5
run dk_cpu PLAYER_BIN=$N/luck_deadk PLAYER_FLIGHT=0 G2048_DEADV=1e5
cmp -s $N/dk_fake.out $N/dk_cpu.out && echo "C=1e5: stand-in and CPU path same bytes" || echo "C=1e5: stand-in and CPU path DIFFERENT"
run dk_fakek PLAYER_BIN=$N/luck_deadk G2048_FAKEGPU=1 G2048_DEADK=1
run dk_cpuk PLAYER_BIN=$N/luck_deadk PLAYER_FLIGHT=0 G2048_DEADK=1
cmp -s $N/dk_fakek.out $N/dk_cpuk.out && echo "K=1: stand-in and CPU path same bytes" || echo "K=1: stand-in and CPU path DIFFERENT"
run dk_fake0 PLAYER_BIN=$N/luck_deadk G2048_FAKEGPU=1
run dk_ref0 PLAYER_BIN=$N/luck_dropin1 G2048_FAKEGPU=1
cmp -s $N/dk_fake0.out $N/dk_ref0.out && echo "no C: same bytes as luck_dropin1" || echo "no C: DIFFERENT from luck_dropin1"
cmp -s $N/dk_fake0.out $N/dk_fake.out && echo "C=1e5 changed no move in 30 games" || echo "C=1e5 changes play: $(paste -d' ' <(awk '{print $NF}' $N/dk_fake0.out) <(awk '{print $NF}' $N/dk_fake.out) | awk '$1!=$2' | wc -l) of 30 games end differently"
