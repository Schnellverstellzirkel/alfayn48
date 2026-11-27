#!/bin/bash
# techA/loss/wv.sh SEED REPS MINSUM (techniques agent A, 2026-11-24, failure study, coordinator's point 1): paired test of the
# merge-toward-the-wall veto (G2048_WALLVETO=MINSUM in luck_t3w) on the live conf from our 31744 arrivals (rule/arr31744_odd.bin,
# 2,161 boards), the pool repeated REPS times (game g starts from board g mod 2161 with its own spawn stream). Read: plain, paired.
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_MASKKEEP G2048_WALLVETO
S=$1; R=$2; M=$3; T=/mnt/steamlibrary/g2048math/techA; O=$T/loss/wv; mkdir -p $O; P=$O/arr31744_odd_x$R.bin
[ -s $P ] || for i in $(seq $R); do cat $T/rule/arr31744_odd.bin; done > $P
G=$(( $(stat -c %s $T/rule/arr31744_odd.bin) / 8 * R ))
export PLAYER_BIN=$T/luck_t3w PLAYER_CONF=$T/surv/flight.conf ASP_FLIGHT=128
[ -s $O/base_$S.out ] && [ $(wc -l < $O/base_$S.out) -ge $G ] || bash runs/player.sh $G $S $O/base_$S.out $P > /dev/null 2>&1
G2048_WALLVETO=$M bash runs/player.sh $G $S $O/veto${M}_$S.out $P > /dev/null 2>&1
echo "veto $M seed $S: $(grep -o 'G2048_WALLVETO=.*' $O/veto${M}_$S.log) | $(grep -o '[0-9.]* s per game per core' $O/veto${M}_$S.log)"
python3 runs/luckfit.py $O/base_$S.out --pair $O/veto${M}_$S.out 2>&1 | tail -2
