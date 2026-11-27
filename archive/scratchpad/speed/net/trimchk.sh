#!/bin/bash
# trimchk.sh (architecture agent, 2026-11-24, scheduling agent's follow_trim.patch): N/luck_trim (live luck.rs + the patch) against
# luck_fol2 and luck_armo. Live conf, own16384 seed 1, 32 games, A's trace and out of traces/reread/own16384_1. Peak RSS per run.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; P=$M/pools/own/own16384.bin; T=$M/traces/reread/own16384_1
run() { local tag=$1 bin=$2; shift 2; ( export PLAYER_BIN=$bin; /usr/bin/time -f "%M" -o $N/tc_$tag.rss bash runs/player.sh 32 1 $N/tc_$tag.out $P "$@" > /dev/null 2>&1 )
  echo "$tag: exit $?, peak RSS $(( $(tail -1 $N/tc_$tag.rss) / 1024 )) MB, $(grep -ho 'moves per game replayed[^|]*' $N/tc_$tag.log | head -1)"; }
same() { cmp -s $N/tc_$1.out $N/tc_$2.out && echo "$1 = $2: same bytes" || echo "$1 vs $2: DIFFERENT"; }
for lo in 16384 31744; do run fol$lo $M/bin/luck_fol2 --follow $T/base.tr:$T/base.out:$lo; run trim$lo $N/luck_trim --follow $T/base.tr:$T/base.out:$lo; same fol$lo trim$lo; done
A="--follow $T/base.tr:$T/base.out:16384 --arms a:0:- --arms b:24576:- --arms c:31744:-"
run armo $M/bin/luck_armo $A; run armt $N/luck_trim $A; same armo armt
for x in a b c; do cmp -s $N/tc_armo.$x.out $N/tc_armt.$x.out && echo "arm $x same" || echo "arm $x DIFFERENT"; done
echo "slot exit $(date +%H:%M)"
