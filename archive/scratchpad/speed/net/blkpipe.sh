#!/bin/bash
# blkpipe.sh UNTIL_EPOCH (architecture agent, 2026-11-21): games/s of the whole player at rung 4 with G2048_UMFORCED=1 (luck_v22f),
# old-form masked tables against block form (runs/player_blkz.conf on the frozen conf), and G2048_PIPE 2, 3, 4 with block form.
# 1,000 games of entry_28672 seed 11 (reference bytes: upair_base.out, luck_v22p) and 100 games of leaf_f94_16384 seed 7 (b61e292c5191)
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
cd /home/amipo/workspace/Glass-of-water/g2048; export G2048_UMFORCED=1 PLAYER_BIN=$M/bin/luck_v22f
left() { echo $(( END - $(date +%s) )); }
for spec in a28:old:2:28 b28:blk:2:28 c28:blk:3:28 a16:old:2:16 b16:blk:2:16 c16:blk:3:16 d28:blk:4:28; do IFS=: read T C P L <<< "$spec"
  if [ $L = 28 ]; then G=1000; S=11; POOL=$M/pools/entry_28672.bin; REF=$N/upair_base.out; NEED=260; else G=100; S=7; POOL=$M/pools/leaf_f94_16384.bin; REF=$N/umf_ref.out; NEED=110; fi
  [ $(left) -lt $NEED ] && { echo "$T skipped: $(left) s left"; continue; }
  if [ $C = old ]; then CF=$N/player_frozen.conf; else CF=$N/player_blkz_frozen.conf; fi
  PLAYER_CONF=$CF G2048_PIPE=$P timeout $(( $(left) - 5 )) /usr/bin/time -f "$T ($C tables, PIPE $P, $G games): %e s wall, %U s user" bash runs/player.sh $G $S $N/bp_$T.out $POOL 2>&1 | grep -E "wall|panicked|failed"
  grep -h "server busy" $N/bp_$T.log | sed 's/.*requests to the GPU/requests/' | cut -c1-140
  cmp -s $REF $N/bp_$T.out && echo "$T: same bytes as the reference" || echo "$T: DIFFERENT from the reference"; done
