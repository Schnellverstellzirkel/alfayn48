#!/bin/bash
# fillchk.sh (architecture agent, 2026-11-23, Lean 9.76): luck_fill (crate21 = crate20 + G2048_PLYSUME, the --plysum gate on the root's empty cells).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live6.conf G2048_FAKEGPU=1; P28=$M/pools/entry_28672.bin; P16=$M/pools/leaf_f94_16384.bin
run() { T=$1; G=$2; P=$3; V=$4; X=$5; env $V bash runs/player.sh $G 41 $N/$T.out $P $X > /dev/null 2>&1; echo "$T done $(date +%H:%M)"; }
same() { cmp -s $N/$1.out $N/$2.out && echo "$3: same bytes" || echo "$3: DIFFERENT"; }
run f_off 30 $P28 "PLAYER_BIN=$N/luck_fill" ""
same f_off d_live "luck_fill, nothing set, against live luck_v22g (28672, 30 games)"
run f_all 6 $P16 "PLAYER_BIN=$N/luck_fill G2048_PLYSUME=0:16" "--plysum 20480:28672:1"
run f_any 6 $P16 "PLAYER_BIN=$N/luck_fill" "--plysum 20480:28672:1"
same f_all f_any "PLYSUME 0:16 against plain --plysum (16384 pool, 6 games)"
run f_none 6 $P16 "PLAYER_BIN=$N/luck_fill G2048_PLYSUME=99:99" "--plysum 20480:28672:1"
run f_base 6 $P16 "PLAYER_BIN=$M/bin/luck_v22g" ""
same f_none f_base "PLYSUME 99:99 against live (16384 pool, 6 games)"
run f_fb 6 $P16 "PLAYER_BIN=$N/luck_fill G2048_PLYSUME=0:2" "--plysum 20480:28672:1"
for t in f_base f_any f_fb; do echo "$t: $(grep -h "plysum\|per game per core" $N/$t.log | cut -c1-200 | tr "\n" " ")"; done # 2>/dev/null | cut -c1-160
for t in f_any f_fb; do echo "$t against base: $(paste -d' ' <(awk '{print $NF}' $N/f_base.out) <(awk '{print $NF}' $N/$t.out) | awk '$1!=$2' | wc -l) of 6 game ends differ"; done
