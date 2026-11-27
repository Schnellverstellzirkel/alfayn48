#!/bin/bash
# cur.sh STEP (networks agent 2026-11-27, whole-frame idea 2, coordinator approved 16:35): reverse curriculum, wave 1.
# The network learns the square frame from its own games. Entries: macroxue d8's boards at tile sum 30592 (square frame), split in
# a train half (wf/cur/train_30592.bin, 489) and a held-out half (held_30592.bin, 488).
#   play:  f94 at rung 3, table-free (wf/tf_r3.conf), from the train half, 4 seeds a board (101 to 104), traced. Card, --gpu 930.
#   fit:   tdtrace TD(0) with the pairwise margin 1000 on those traces, tables 6 to 10 (tile sums from 30720), eta 0.01, 3 epochs,
#          every 10th game held out. CPU, about 7 GB (private copy of the network). Out: wf/cur/w1.bin (5.9 GB on /, delete the old one).
#   judge: w1.bin against f94, both at rung 3 table-free from the held-out half, seeds 201 and 202, the same seeds in both arms. Card.
#          Read: win, deaths in 30720-31743 and the square kept (wf/cur/readc.py). Networks are judged at rung 3 and never by score.
# Waves 2 and 3 (entries at 28672 and 25600) train table 5, which every board under 30720 reads. They need the frame-keyed tables
# of idea 4 first (a table index of their own for square boards), so that row boards keep their bytes.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; W=$S/wf; C=$W/cur; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN PLAYER_CONF PLAYER_FLIGHT PLAYER_NET G2048_U6LOG
case $1 in
play) N=$(( $(stat -c %s $C/train_30592.bin) / 8 ))
  for s in 101 102 103 104; do [ -s $C/p0_$s.out ] || PLAYER_CONF=$W/tf_r3.conf bash runs/player.sh $N $s $C/p0_$s.out $C/train_30592.bin --trace $C/p0_$s.bin --tracex | tail -1 | cut -c1-200; done ;;
fit) export G2048_TDMARGIN=1000 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_TDLOAD=0,1,2,3,4,5,6,7,8,9,10 G2048_TDCOW=1 G2048_NETSHARE=0
  $M/tgt_net/release/tdtrace $M/nets/j11_ema_f94.bin 8x6 $C/w1.bin --tables 6,7,8,9,10 --lo 30720 --hi 65536 --eta 0.01 --epochs 3 --hold 10 $C/p0_101.bin $C/p0_102.bin $C/p0_103.bin $C/p0_104.bin 2>&1 | grep -v "afterstates outside" ;;
judge) N=$(( $(stat -c %s $C/held_30592.bin) / 8 ))
  for s in 201 202; do for a in f94 w1; do net=$M/nets/j11_ema_f94.bin; [ $a = w1 ] && net=$C/w1.bin
    [ -s $C/j_${a}_$s.out ] || PLAYER_NET=$net PLAYER_CONF=$W/tf_r3.conf bash runs/player.sh $N $s $C/j_${a}_$s.out $C/held_30592.bin --trace $C/j_${a}_$s.bin --tracex | tail -1 | cut -c1-200; done; done
  python3 $C/readc.py ;;
esac
