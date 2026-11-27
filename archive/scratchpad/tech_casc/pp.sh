#!/bin/bash
# techniques agent A 2026-11-22: does the win-probability policy of the frames 14..8 and 14..7 (chained, low mask 0.05 left to the
# score frames) beat the score-mode frames in the 128 step and the cascade? 909 entry boards at sum 32512 x 4, paired, one binary, frozen conf.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_casc; T=$S/tech_target/release/tb; M=/mnt/steamlibrary/g2048math; O=$M/tech_casc; R=/home/amipo/workspace/Glass-of-water/g2048/runs/tbspec
cd /home/amipo/workspace/Glass-of-water/g2048; W=$M/nets/j11_ema_f94.bin; F7=$R/f94c_g7_14_13_12_11_10_9_8_7.txt; F8=$R/f94c_g7_14_13_12_11_10_9_8.txt
( export G2048_LOADFROM=32768 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
  $T solve $F7 $W 8x6 $O/pp7.pol --prob 0 --low 0.05 $O/pp7.low | grep -v half-sum | tail -2
  $T solve $F8 $W 8x6 $O/pp8.pol --prob 0 --low 0.05 $O/pp8.low --next $F7:$O/v87.val | grep -v half-sum | tail -2 )
export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_keep PLAYER_CONF=$S/tech_frozen_0113.conf
N=$(( $(stat -c %s $D/e32512x4.bin) / 8 ))
$S/tech_player.sh $N 47 $D/ppbase.out $D/e32512x4.bin > $D/ppbase.txt 2>&1
PLAYER_TBFIRST="--tb $F8:$O/pp8.pol::$O/pp8.low --tb $F7:$O/pp7.pol::$O/pp7.low" $S/tech_player.sh $N 47 $D/pparm.out $D/e32512x4.bin > $D/pparm.txt 2>&1
grep -h "frames" $D/ppbase.txt $D/pparm.txt | head -4
echo "prob frames 14..8+14..7 from 32512: $(python3 runs/luckfit.py $D/ppbase.out --pair $D/pparm.out | tail -1)" > $D/pp_result.txt; cat $D/pp_result.txt
