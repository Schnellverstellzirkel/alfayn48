#!/bin/bash
# replay.sh (tech A 2026-11-26): architecture's st13ss1_own23552_2 arm (runs/player_st13ss1.conf, luck_v34, FLIGHT 256) replayed
# chunk by chunk (250 games, own23552 seed 2) with --trace --tracex, to find the first divergence of each flipped game against the
# control trace. Each chunk's out must equal the pairtest's t_cN.out (byte check). Three passes for chunks lost to a full card.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
F=/mnt/steamlibrary/g2048math/techA/flip13/rep; mkdir -p $F; P=/mnt/steamlibrary/g2048math/pools/own/own23552.bin
for pass in 1 2 3; do for n in $(seq 0 250 5750); do
  g=250; [ $n = 5750 ] && g=107
  [ -s $F/c$n.out ] && continue
  env PLAYER_CONF=runs/player_st13ss1.conf bash runs/player.sh $g 2 $F/c$n.part $P --first $n --trace $F/c$n.tr --tracex > $F/c$n.run 2>&1 && mv $F/c$n.part $F/c$n.out
  cmp -s $F/c$n.out /mnt/steamlibrary/g2048math/pairtest/st13ss1_own23552_2/t_c$n.out && echo "c$n same bytes" || echo "c$n DIFFERS"
done; done
