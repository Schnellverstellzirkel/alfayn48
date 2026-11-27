#!/bin/bash
# networks agent 2026-11-22: leaf values of f94 and win1m on the arrival pools (vmoves), for the level at the seam and the 1-ply move disagreement
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
V=/mnt/steamlibrary/g2048math/tgt_net/release/vmoves
for net in j11_ema_f94 win1m_f94; do
  G2048_VMLOAD=2,3,4,5 $V /mnt/steamlibrary/g2048math/nets/$net.bin 8x6 /mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wvm/${net}_16384.txt
  G2048_VMLOAD=2,3,4,5 $V /mnt/steamlibrary/g2048math/nets/$net.bin 8x6 /mnt/steamlibrary/g2048math/pools/entry_28672_to31744.bin /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wvm/${net}_28672.txt
  G2048_VMLOAD=6,7,8,9,10 $V /mnt/steamlibrary/g2048math/nets/$net.bin 8x6 /mnt/steamlibrary/g2048math/pools/entry_30720_to31744.bin /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wvm/${net}_30720.txt
  G2048_VMLOAD=6,7,8,9,10 $V /mnt/steamlibrary/g2048math/nets/$net.bin 8x6 /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/wvm/${net}_31744.txt
done
