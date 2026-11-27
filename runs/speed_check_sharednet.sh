#!/bin/bash
# runs/speed_check_sharednet.sh OLD_LUCK NEW_LUCK [GAMES] [gpu]: the check of runs/speed_apply_sharednet.py (speed agent,
# 2026-11-19). OLD_LUCK = luck built before the script (private weights), NEW_LUCK = luck built after it (the network
# mapped from its shared copy on the data disk, made at the first run). Both play the same GAMES games (default 48) of
# the table-free network player from pools/leaf_f94_16384.bin, seed 3, and the full player of runs/player.conf
# (runs/player.sh, 32 games, seed 31). Every --out file of NEW must be the same bytes as OLD's. With "gpu" the
# flight runs too (declare the GPU). One thread, 25 minutes. Memory: the full player loads two networks (f94 and
# weights/x19x.bin), so its private run holds 12 GB (the 2026-11-19 run declared 8 and the machine ran out of memory):
# The full player runs with PLAYER_FLIGHT=0 (the CPU path, same bytes as the flight), since this check declares no GPU.
#   runs/qrun.sh net 1 13 --membound --yield -- runs/speed_check_sharednet.sh target/release/luck_before target/release/luck
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
OLD=$1; NEW=$2; G=${3:-48}; GPU=$4; M=/mnt/steamlibrary/g2048math; T=$(mktemp -d); bad=0
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 RAYON_NUM_THREADS=1
one() { bin=$1; out=$2; shift 2; /usr/bin/time -f "%U" -o $T/time $bin $M/nets/j11_ema_f94.bin 8x6 $G 3 3 --pool $M/pools/leaf_f94_16384.bin --out $out "$@" > $T/log 2>&1 || { echo "FAILED: $bin $*"; tail -3 $T/log; bad=1; }; tail -1 $T/time; }
pair() { name=$1; shift; a=$(G2048_NETSHARE=0 one $OLD $T/a.out "$@"); b=$(one $NEW $T/b.out "$@")
  if [ -s $T/a.out ] && cmp -s $T/a.out $T/b.out; then echo "same   $name: private $a s, shared $b s of CPU"; else echo "DIFFERENT   $name"; bad=1; cp $T/a.out $T/a_$RANDOM.out; cp $T/b.out $T/b_$RANDOM.out; fi; }
pair "plain 3-ply"
pair "the depth rule (5-ply at 0 to 2 empty cells, --cprob 0.2)" --plyempty 0:5,1:5,2:5 --cprob 0.2
pair "plain 3-ply with --fold" --fold
pair "the depth rule with --fold" --plyempty 0:5,1:5,2:5 --cprob 0.2 --fold
pair "lazy load (--lazy)" --lazy
[ "$GPU" = gpu ] && pair "the depth rule through the flight" --plyempty 0:5,1:5,2:5 --cprob 0.2 --gpuflight 64
for v in old new; do bin=$OLD; [ $v = new ] && bin=$NEW
  PLAYER_FLIGHT=0 PLAYER_BIN=$bin bash runs/player.sh 32 31 $T/p_$v.out $M/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 > $T/p_$v.log 2>&1 || { echo "FAILED: the full player with $bin"; bad=1; }; done
if [ -s $T/p_old.out ] && cmp -s $T/p_old.out $T/p_new.out; then echo "same   the full player of runs/player.conf (32 games)"; else echo "DIFFERENT   the full player"; bad=1; fi
if [ $bad = 0 ]; then echo "ALL SAME"; rm -r "$T"; else echo "FAILED (files in $T)"; fi; exit $bad
