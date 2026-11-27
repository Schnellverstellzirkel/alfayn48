#!/bin/bash
# data agent: overlays of the derived nets against f94 (G2048OV2), each checked bit for bit against its full file
set -e
M=/mnt/steamlibrary/g2048math; T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ovl/repr_netovl; B=$M/nets/j11_ema_f94.bin
for n in blk1 stg tgtp tgtm stg2; do
  via=""; [ $n = stg2 ] && via=$M/ovl/stg_f94.ovl
  $T diff $B $M/nets/${n}_f94.bin $M/ovl/${n}_f94.ovl $via | grep -v "^  block"
  $T check $B $M/ovl/${n}_f94.ovl $M/nets/${n}_f94.bin
done
ls -la $M/ovl
