#!/bin/bash
# techA/surv/as40cont.sh (techniques agent A, 2026-11-24): as40 as a standing arm (coordinator). seqarm stopped as40 at look 2 (2,964 games of
# own16384 seed 2); this plays the games seqarm would have played as chunks 3 and 4 (--first 2964, 2,964 games), then reads all 5,928 pairs.
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP
O=/mnt/steamlibrary/g2048math/techA/surv/a2; P=/mnt/steamlibrary/g2048math/pools/own/own16384.bin
read -r BO BT < <(python3 runs/sched/bases.py find $P 2 5928) || { echo "no base"; exit 3; }
export PLAYER_BIN=/mnt/steamlibrary/g2048math/techA/luck_t3a; F="--follow $BT:$BO:16384"; A="--aftershock 16384:31744:40:1"
[ $(wc -l < $O/as40.out) = 2964 ] || { echo "as40.out is not 2,964 games"; exit 3; }
bash runs/player.sh 1 2 $O/cont.probe.out $P --first 3 $A $F > /dev/null 2>&1
cmp -s $O/cont.probe.out <(sed -n 4p $O/as40.0.out) || { echo "PROBE FAILED: game 3 differs from chunk 0"; exit 3; }; echo "probe passed $(date +%H:%M)"
bash runs/player.sh 2964 2 $O/as40.23.out $P --first 2964 $A $F > /dev/null 2>&1
[ $(wc -l < $O/as40.23.out) = 2964 ] || { echo "the continuation failed"; exit 3; }
cat $O/as40.out $O/as40.23.out > $O/as40_5928.out; echo "cost $(grep -o '[0-9.]* s per game per core' $O/as40.23.log), $(grep -o 'aftershock.*' $O/as40.23.log)"
head -5928 $BO > $O/base5928.out; python3 runs/luckfit.py $O/base5928.out --pair $O/as40_5928.out 2>&1 | tail -8
