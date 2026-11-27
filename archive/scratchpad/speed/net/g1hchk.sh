#!/bin/bash
# g1hchk.sh (architecture agent, 2026-11-22): the drop-in of the gated max backup (crate18 = live src of 20:40 + G2048_MAXLAM/MAXLAMLO only,
# binary luck_g1h) on the CPU: 30 games of entry_28672 seed 41 on player_live5.conf.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live5.conf; P28=$M/pools/entry_28672.bin
run() { T=$1; shift; env "$@" bash runs/player.sh 30 41 $N/$T.out $P28 > /dev/null 2>&1; echo "$T done $(date +%H:%M)"; }
run h_off PLAYER_BIN=$N/luck_g1h G2048_FAKEGPU=1
cmp -s $N/h_off.out $N/ml_ref0.out && echo "off: same bytes as luck_v22u" || echo "off: DIFFERENT from luck_v22u"
run h_fake PLAYER_BIN=$N/luck_g1h G2048_FAKEGPU=1 G2048_MAXLAM=0.1 G2048_MAXLAMLO=32512
run h_ref PLAYER_BIN=$N/luck_maxlam3 G2048_FAKEGPU=1 G2048_MAXLAM=0.1 G2048_MAXLAMLO=32512
cmp -s $N/h_fake.out $N/h_ref.out && echo "g1h: same bytes as luck_maxlam3 (the tested arm)" || echo "g1h: DIFFERENT from luck_maxlam3"
run h_cpu PLAYER_BIN=$N/luck_g1h PLAYER_FLIGHT=0 G2048_MAXLAM=0.1 G2048_MAXLAMLO=32512
cmp -s $N/h_fake.out $N/h_cpu.out && echo "g1h: stand-in and CPU path same bytes" || echo "g1h: stand-in and CPU path DIFFERENT"
cmp -s $N/h_fake.out $N/h_off.out && echo "g1h changed no game of 30" || echo "g1h changes the end of $(paste -d' ' <(awk '{print $NF}' $N/h_off.out) <(awk '{print $NF}' $N/h_fake.out) | awk '$1!=$2' | wc -l) of 30 games"
