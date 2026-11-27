#!/bin/bash
# deadpair.sh UNTIL_EPOCH (architecture agent, 2026-11-22): paired tests of G2048_DEADV (THEORY 9.50: a dead board inside the search
# worth -C instead of 0) on the live player (player_live3.conf, copy of runs/player.conf of 01:14), binary luck_deadk for every arm.
# Arms (networks agent 02:27): base; fixed C = 3e4, 1e5, 3e5, 1e6 (c4 c5 c3e5 c6); relative K = 0.5, 1, 3.5 (G2048_DEADK: a dead
# child worth -K times the weighted mean of its live siblings; k05 k1 k35). Pools: entry_28672 (1,000 games a seed, seeds 40 on),
# leaf_f94_16384 (1,000 games a seed, seeds 60 on), pool_start.bin (500 games a seed, seeds 32001 on). Resumable; first a card check: 30 games of entry_28672 seed 41 at C = 1e5 against
# the CPU stand-in's bytes (dk_fake.out of deadchk.sh).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
P28=$M/pools/entry_28672.bin; P16=$M/pools/leaf_f94_16384.bin; P0=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pool_start.bin
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live3.conf PLAYER_BIN=$N/luck_deadk
exec 9> $N/deadpair.lock; flock -n 9 || { echo "another slot holds the lock"; exit 0; }
left() { echo $(( END - $(date +%s) )); }
if [ ! -s $N/dk_card.out ]; then G2048_DEADV=1e5 bash runs/player.sh 30 41 $N/dk_card.out $P28 > /dev/null 2>&1
  cmp -s $N/dk_card.out $N/dk_fake.out && echo "card check: C=1e5 on the card, same bytes as the stand-in" || { echo "card check: DIFFERENT from the stand-in, no pairs"; exit 1; }; fi
if [ ! -s $N/dk_cardk.out ]; then G2048_DEADK=1 bash runs/player.sh 30 41 $N/dk_cardk.out $P28 > /dev/null 2>&1
  cmp -s $N/dk_cardk.out $N/dk_fakek.out && echo "card check: K=1 on the card, same bytes as the stand-in" || { echo "card check: K=1 DIFFERENT from the stand-in, no pairs"; exit 1; }; fi
run() { local out=$1 pool=$2 seed=$3 games=$4 arm=$5 need=$6; [ -s $out ] && return 0; [ $(left) -lt $need ] && return 1
  unset G2048_DEADV G2048_DEADK
  case $arm in c4) export G2048_DEADV=3e4;; c5) export G2048_DEADV=1e5;; c3e5) export G2048_DEADV=3e5;; c6) export G2048_DEADV=1e6;;
    k02) export G2048_DEADK=0.2;; k05) export G2048_DEADK=0.5;; k1) export G2048_DEADK=1;; k35) export G2048_DEADK=3.5;; esac
  local t0=$(date +%s)
  timeout $(( $(left) - 5 )) bash runs/player.sh $games $seed $out.part $pool > /dev/null 2>&1 && [ $(wc -l < $out.part) -eq $games ] \
    && { mv $out.part $out; echo "$(basename $out): $(( $(date +%s) - t0 )) s ($(date +%H:%M))"; return 0; }
  rm -f $out.part; echo "$(basename $out): stopped at $(date +%H:%M)"; return 1; }
ARMS="base k05 k1 k02 c4 c5 k35 c3e5 c6"   # 03:00 (THEORY 9.51): small gaps first, the large ones last
go() { for k in 1 2 3 4 5 6 7 8; do
    for arm in $ARMS; do run $N/dpm_${arm}_$((39 + k)).out $P28 $((39 + k)) 1000 $arm 400 || return; done
    for arm in $ARMS; do run $N/dp16_${arm}_$((59 + k)).out $P16 $((59 + k)) 1000 $arm 700 || return; done
    for arm in $ARMS; do run $N/dpe_${arm}_$((32000 + k)).out $P0 $((32000 + k)) 500 $arm 800 || return; done; done; }
go
pairs() { local pre=$1 arm=$2 a="" b=""; for f in $N/${pre}_${arm}_*.out; do [ -e "$f" ] || continue; s=${f##*_}; s=${s%.out}; [ -s $N/${pre}_base_$s.out ] && { a="$a $N/${pre}_base_$s.out"; b="$b $f"; }; done
  [ -n "$a" ] && python3 runs/luckfit.py $a --pair $b --both 2>&1 | tail -3; }
for p in dpm dp16 dpe; do for arm in $ARMS; do [ $arm = base ] && continue; echo "== $p: base against $arm"; pairs $p $arm; python3 $N/stageout.py $p $arm; done; done
