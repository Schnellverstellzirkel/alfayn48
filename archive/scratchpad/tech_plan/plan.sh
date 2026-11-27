#!/bin/bash
# techniques agent A 2026-11-22: worth of the plan at the last step (measurement only). Frames W7 (14..7) and W8 (14..8, chained), probability
# mode with a misplaced 128 worth W: --prob W for a goal 128 not next to its twin, G2048_VREF = 2W so that a goal board outside the next
# frame's placements is worth W. Probe = start of the 128 step (empty small region plus one spawn) in the row, snake and block placements.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_plan; T=$S/tech_target/release/tb; M=/mnt/steamlibrary/g2048math; O=$M/tech_plan; mkdir -p $O
cd /home/amipo/workspace/Glass-of-water/g2048; export G2048_LOADFROM=32768 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10; W=$M/nets/j11_ema_f94.bin
for PW in 0.78 0; do
  G2048_PROBEOUT=$D/s7_$PW.txt $T solve $D/W7.txt $W 8x6 $O/x.pol --prob $PW --values $O/W7_$PW.val --probe $D/start.bin | grep -v half-sum | tail -2
  G2048_VREF=$(python3 -c "print(2*$PW)") G2048_PROBEOUT=$D/s8_$PW.txt $T solve $D/W8.txt $W 8x6 $O/x.pol --prob $PW --next $D/W7.txt:$O/W7_$PW.val --probe $D/start.bin | grep -v half-sum | tail -2
  rm -f $O/W7_$PW.val
done
rm -f $O/x.pol
