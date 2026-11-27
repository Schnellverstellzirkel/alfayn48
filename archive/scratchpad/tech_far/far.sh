#!/bin/bash
# techniques agent A 2026-11-22: the graded far row (macroxue's work area) as a soft leaf term, gated to tile sums 28672 to 30720.
# 6,000 pairs from the first board at 28672 of rung-4 games from empty; arms C = 0.005 and 0.02 per rank over rank 2; one binary; frozen conf.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_far; M=/mnt/steamlibrary/g2048math/tech_far; mkdir -p $M
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_CONF=$S/tech_frozen_0113.conf
python3 -c "d=open('$D/p28672.bin','rb').read(); open('$D/p32.bin','wb').write(d[:256])"
PLAYER_BIN=$S/tech_luck_tbf $S/tech_player.sh 32 71 $D/s_old.out $D/p32.bin > /dev/null 2>&1
PLAYER_BIN=$S/tech_luck_far $S/tech_player.sh 32 71 $D/s_new.out $D/p32.bin > /dev/null 2>&1
cmp -s $D/s_old.out $D/s_new.out && echo "off flag: same bytes" > $D/smoke.txt || echo "off flag: DIFFER" > $D/smoke.txt
export PLAYER_BIN=$S/tech_luck_far
$S/tech_player.sh 6000 71 $D/base.out $D/p28672.bin --trace $M/base.tr --tracex > $D/base.txt 2>&1
G2048_LEAFFAR=0.005:2:28672:30720 $S/tech_player.sh 6000 71 $D/a.out $D/p28672.bin --trace $M/a.tr --tracex > $D/a.txt 2>&1
G2048_LEAFFAR=0.02:2:28672:30720 $S/tech_player.sh 6000 71 $D/b.out $D/p28672.bin --trace $M/b.tr --tracex > $D/b.txt 2>&1
{ cat $D/smoke.txt; echo "C 0.005: $(python3 runs/luckfit.py $D/base.out --pair $D/a.out | tail -1)"; echo "C 0.02: $(python3 runs/luckfit.py $D/base.out --pair $D/b.out | tail -1)"; } > $D/result.txt; cat $D/result.txt
