#!/bin/bash
# cls.sh (networks agent): archcal trace classes (0 in list, 1 list exit, 2 cap exit, 3 target) of every legal move at the divergence
# boards, through the live uni6x table and the arm's sums1 mask, for the arm's and the control's divergence moves.
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
for a in arm ctl; do
  /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv/archcal trace /mnt/steamlibrary/g2048math/nets/x19x_ema.bin 8x6 /mnt/steamlibrary/g2048math/blkz/uni6x /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/u6flip/${a}_live.rec 30720 32849 -- /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/u6flip/$a.tr
  /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv/archcal trace /mnt/steamlibrary/g2048math/nets/x19x_ema.bin 8x6 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/lean_exits/uni6x_ss1b64 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/u6flip/${a}_ss1.rec 30720 32849 -- /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/u6flip/$a.tr
done
