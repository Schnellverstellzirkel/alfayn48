#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_wide; C=$S/tech_casc; M=/mnt/steamlibrary/g2048math; O=$M/tech_casc; R=/home/amipo/workspace/Glass-of-water/g2048/runs/tbspec
cd /home/amipo/workspace/Glass-of-water/g2048; F7=$R/f94c_g7_14_13_12_11_10_9_8_7.txt; F8=$R/f94c_g7_14_13_12_11_10_9_8.txt
export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_tbf PLAYER_CONF=$S/tech_frozen_0113.conf
python3 -c "d=open('$C/e32512x4.bin','rb').read(); open('$D/e2.bin','wb').write(d[:8*1818])"
$S/tech_player.sh 1818 49 $D/tb.out $D/e2.bin --trace $D/tb.tr --tracex > $D/tb.txt 2>&1
PLAYER_TBFIRST="--tb $F8:$O/pp8.pol::$O/pp8.low --tb $F7:$O/pp7.pol::$O/pp7.low" $S/tech_player.sh 1818 49 $D/tp.out $D/e2.bin --tbfirst 32512:32768:2 --trace $D/tp.tr --tracex > $D/tp.txt 2>&1
