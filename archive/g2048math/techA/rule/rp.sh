#!/bin/bash
# techA/rule/rp.sh TREE SEED GAMES (techniques agent A, 2026-11-24, round 4 play arm): from our 31744 arrivals (pools/arr31744_ours.bin), the
# live conf against the same conf with uni8q's mask replaced by the rule of TREE (--rulepol TREE:1: tree + exceptions, unseen class -> search).
# Both arms on luck_t3r (src_t3 + rulepol), 128 games in flight (flight.conf, same bytes). Read: luckfit --pair.
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP
T=$1; S=$2; G=$3; P=/mnt/steamlibrary/g2048math/pools/arr31744_ours.bin; O=/mnt/steamlibrary/g2048math/techA/rule/play; n=$(basename $T)
export PLAYER_BIN=/mnt/steamlibrary/g2048math/techA/luck_t3r PLAYER_CONF=/mnt/steamlibrary/g2048math/techA/surv/flight.conf ASP_FLIGHT=128
[ -s $O/base_$S.out ] && [ $(wc -l < $O/base_$S.out) -ge $G ] || bash runs/player.sh $G $S $O/base_$S.out $P > /dev/null 2>&1
bash runs/player.sh $G $S $O/${n}_$S.out $P --rulepol $T:1 > /dev/null 2>&1
echo "$n seed $S: $(grep -o 'rulepol.*' $O/${n}_$S.log) | $(grep -o '[0-9.]* s per game per core' $O/${n}_$S.log)"
head -$G $O/base_$S.out > $O/base_${S}_$G.out; python3 runs/luckfit.py $O/base_${S}_$G.out --pair $O/${n}_$S.out 2>&1 | tail -3
