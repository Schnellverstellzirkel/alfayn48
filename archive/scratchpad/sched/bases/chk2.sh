#!/bin/bash
# luck_fol2 (shared tree 00:07, md5 accdca78) against luck_fol bases: 16 games from split28672 seed 1 (base and the sq8y arm
# with --follow from 31744), 10 games from empty seed 9901; each must equal the first lines written by luck_fol
cd /home/amipo/workspace/Glass-of-water/g2048; S=$(dirname $0); R=/mnt/steamlibrary/g2048math/traces/reread/split28672_1; P=/mnt/steamlibrary/g2048math/pools/own/split28672.bin
export PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_fol2; unset PLAYER_DROP
t0=$(date +%s); bash runs/player.sh 16 1 $S/f2_base.out $P > /dev/null; echo "base 16: $(( $(date +%s) - t0 )) s"
head -16 $R/base.out | cmp - $S/f2_base.out && echo "BASE OK" || echo "BASE DIFFERS"
t0=$(date +%s); PLAYER_DROP=sq8y bash runs/player.sh 16 1 $S/f2_sq8y.out $P --follow $R/base.tr:$R/base.out:31744 > /dev/null; echo "arm 16: $(( $(date +%s) - t0 )) s"
head -16 $R/sq8y.out | cmp - $S/f2_sq8y.out && echo "ARM OK" || echo "ARM DIFFERS"
B=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_10_9901.out
t0=$(date +%s); bash runs/player.sh 10 9901 $S/f2_empty.out "" > /dev/null; echo "empty 10: $(( $(date +%s) - t0 )) s"
cmp $B $S/f2_empty.out && echo "EMPTY OK" || echo "EMPTY DIFFERS"
grep -E "^luck \| (pool|threads|--gpuflight)" $S/f2_base.log | head -3
