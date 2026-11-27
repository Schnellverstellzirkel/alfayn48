#!/bin/bash
# techniques agent A 2026-11-22: frames before the masked tables from sum 32512 (--tbfirst 32512:32768:2). Arm P = the win-probability
# frames 14..8 and 14..7 (low mask 0.05), arm Q = the score-mode chained frames f94ch 14..8 and 14..7. Base = the player. One binary, frozen conf.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_casc; M=/mnt/steamlibrary/g2048math; O=$M/tech_casc; R=/home/amipo/workspace/Glass-of-water/g2048/runs/tbspec
cd /home/amipo/workspace/Glass-of-water/g2048; F7=$R/f94c_g7_14_13_12_11_10_9_8_7.txt; F8=$R/f94c_g7_14_13_12_11_10_9_8.txt
export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_tbf PLAYER_CONF=$S/tech_frozen_0113.conf
N=$(( $(stat -c %s $D/e32512x4.bin) / 8 ))
$S/tech_player.sh $N 47 $D/pfbase.out $D/e32512x4.bin > $D/pfbase.txt 2>&1
PLAYER_TBFIRST="--tb $F8:$O/pp8.pol::$O/pp8.low --tb $F7:$O/pp7.pol::$O/pp7.low" $S/tech_player.sh $N 47 $D/pfP.out $D/e32512x4.bin --tbfirst 32512:32768:2 > $D/pfP.txt 2>&1
PLAYER_TBFIRST="--tb $F8:$M/tb/f94ch_f94c_g7_14_13_12_11_10_9_8.pol --tb $F7:$M/tb/f94ch_f94c_g7_14_13_12_11_10_9_8_7.pol" $S/tech_player.sh $N 47 $D/pfQ.out $D/e32512x4.bin --tbfirst 32512:32768:2 > $D/pfQ.txt 2>&1
{ echo "P (win-probability frames first): $(grep -h tbfirst $D/pfP.log) | $(python3 runs/luckfit.py $D/pfbase.out --pair $D/pfP.out | tail -1)"
  echo "Q (score frames first): $(grep -h tbfirst $D/pfQ.log) | $(python3 runs/luckfit.py $D/pfbase.out --pair $D/pfQ.out | tail -1)"
  echo "P - Q: $(python3 runs/luckfit.py $D/pfQ.out --pair $D/pfP.out | tail -1)"
  echo "same bytes check, base against the old base: $(cmp -s $D/pfbase.out $D/ppbase.out && echo same || echo differ)"; } > $D/pf_result.txt; cat $D/pf_result.txt
