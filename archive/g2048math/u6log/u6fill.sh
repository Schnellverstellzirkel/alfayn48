#!/bin/bash
# u6fill.sh (architecture agent 2026-11-25 22:00, the coordinator's order): a card filler that plays the live conf (runs/player.conf)
# from an empty board on fresh seeds, in chunks of 250 games (luck --first), for two uses: headline games (out files) and the data
# agent's real-play coverage of uni6x (G2048_U6LOG records). It yields to real card jobs; a stop loses one chunk at most.
#   out:  /mnt/steamlibrary/g2048math/u6log/out/e<SEED>_c<K>.out   (games K*250 .. K*250+249 of SEED; a finished chunk only)
#   logs: /mnt/steamlibrary/g2048math/u6log/rec/e<SEED>_c<K>/u6_<SEED>_<FIRST>_<PID>.bin   (16-byte records, see src/bin/luck.rs
#         G2048_U6LOG; a chunk's directory gets its name only when the chunk ended with all its games, so no duplicates)
# The binary: bin/luck_v34 (G2048_U6LOG, byte-checked against luck_v26 by chk34.sh) when u6log/v34.ok exists, else bin/luck_v33
# with no records (the same moves: luck_v33 equals luck_v26 by chk33). Seeds 41001 to 41040 (no base or headline used them).
M=/mnt/steamlibrary/g2048math; U=$M/u6log; cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF G2048_U6LOG G2048_MSTORE G2048_MSMISS G2048_BLIST
N=250; for S in $(seq 41001 41040); do for K in 0 1; do O=$U/out/e${S}_c${K}.out
  [ -s $O ] && continue
  if [ -f $U/v34.ok ]; then B=$M/bin/luck_v34; R=$U/rec/e${S}_c${K}; rm -rf "${R:?}.part"; LOG=$R.part; else B=$M/bin/luck_v33; R=""; LOG=""; fi
  t0=$(date +%s); PLAYER_CONF=$U/player_f256.conf G2048_U6LOG=$LOG PLAYER_BIN=$B bash runs/player.sh $N $S $O.part "" --first $((K * N)) > $U/out/e${S}_c${K}.part.txt 2>&1
  n=$(grep -c . $O.part 2>/dev/null); if [ "$n" != "$N" ]; then echo "u6fill: seed $S chunk $K failed ($n of $N games, $(date +%H:%M))"; tail -3 $U/out/e${S}_c${K}.part.txt; exit 3; fi
  mv $O.part $O; [ -n "$R" ] && { rm -rf "${R:?}"; mv $R.part $R; }
  echo "u6fill: seed $S chunk $K, $N games in $(( $(date +%s) - t0 )) s with $(basename $B) ($(date +%H:%M)): $(tail -1 $U/out/e${S}_c${K}.part.txt)"
done; done; echo "u6fill: all 40 seeds played ($(date +%H:%M))"
