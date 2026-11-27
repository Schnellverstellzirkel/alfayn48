#!/bin/bash
# techA/rule/mk.sh KEYS SEED GAMES (techniques agent A, 2026-11-24): the live conf against the same conf with uni8q's mask (umask table 1)
# kept only on the boards listed in KEYS (G2048_MASKKEEP), from the odd-index boards of our 31744 arrivals (rule/arr31744_odd.bin: data closes on the even ones); both arms on luck_t3m, 128 games in flight. Read: plain.
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_MASKKEEP
K=$1; S=$2; G=$3; P=/mnt/steamlibrary/g2048math/techA/rule/arr31744_odd.bin; O=/mnt/steamlibrary/g2048math/techA/rule/play; n=$(basename $K .u64)
export PLAYER_BIN=/mnt/steamlibrary/g2048math/techA/luck_t3m PLAYER_CONF=/mnt/steamlibrary/g2048math/techA/surv/flight.conf ASP_FLIGHT=128
[ -s $O/mobase_$S.out ] && [ $(wc -l < $O/mobase_$S.out) -ge $G ] || bash runs/player.sh $G $S $O/mobase_$S.out $P > /dev/null 2>&1
G2048_MASKKEEP=$K:1 bash runs/player.sh $G $S $O/mk_${n}_$S.out $P > /dev/null 2>&1
echo "$n seed $S: $(grep -o 'G2048_MASKKEEP: [0-9].*' $O/mk_${n}_$S.log) | $(grep -o '[0-9.]* s per game per core' $O/mk_${n}_$S.log)"
head -$G $O/mobase_$S.out > $O/mobase_${S}_$G.out; python3 runs/luckfit.py $O/mobase_${S}_$G.out --pair $O/mk_${n}_$S.out 2>&1 | tail -2
