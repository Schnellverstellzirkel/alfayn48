#!/bin/bash
# trim2chk.sh (architecture agent, 2026-11-24): N/luck_trim2 (luck_trim + only the games first .. first+games keep their trace)
# against M/bin/luck_trim. Live conf, own16384 seed 1, A's files of traces/reread/own16384_1: 16 games at --first 0 and at --first 40
# with --follow 31744, and --first 40 with --arms a:0, b:24576, c:31744 (OUT and each arm file).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; P=$M/pools/own/own16384.bin; T=$M/traces/reread/own16384_1
run() { local tag=$1 bin=$2; shift 2; ( export PLAYER_BIN=$bin; bash runs/player.sh 16 1 $N/t2_$tag.out $P "$@" > /dev/null 2>&1 ); echo "$tag: exit $?, $(wc -l < $N/t2_$tag.out) lines, $(grep -ho 'moves per game replayed[^|]*' $N/t2_$tag.log | head -1)"; }
same() { cmp -s $N/t2_$1.out $N/t2_$2.out && echo "$1 = $2: same bytes" || echo "$1 vs $2: DIFFERENT"; }
F="--follow $T/base.tr:$T/base.out:31744"
run a0 $M/bin/luck_trim $F; run b0 $N/luck_trim2 $F; same a0 b0
run a40 $M/bin/luck_trim $F --first 40; run b40 $N/luck_trim2 $F --first 40; same a40 b40
A="--follow $T/base.tr:$T/base.out:16384 --first 40 --arms a:0:- --arms b:24576:- --arms c:31744:-"
run am $M/bin/luck_trim $A; run bm $N/luck_trim2 $A; same am bm
for x in a b c; do cmp -s $N/t2_am.$x.out $N/t2_bm.$x.out && echo "arm $x same" || echo "arm $x DIFFERENT"; done
echo "slot exit $(date +%H:%M)"
