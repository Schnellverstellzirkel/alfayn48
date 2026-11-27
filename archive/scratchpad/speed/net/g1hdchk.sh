#!/bin/bash
# g1hdchk.sh (architecture agent, 2026-11-23): the near-death gate of THEORY 9.73 (crate20 = live src of 01:30 + G2048_MAXLAMD only,
# binary luck_g1hd). CPU only: the stand-in of the card path and the CPU path; the card check runs at the head of the arm slot. 30 games of entry_28672 seed 41 on player_live6.conf (g1h live: MAXLAM 0.1, LO 32512).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live6.conf; P28=$M/pools/entry_28672.bin
run() { T=$1; shift; env "$@" bash runs/player.sh 30 41 $N/$T.out $P28 > /dev/null 2>&1; echo "$T done $(date +%H:%M)"; }
same() { cmp -s $N/$1.out $N/$2.out && echo "$3: same bytes" || echo "$3: DIFFERENT"; }
run d_live PLAYER_BIN=$M/bin/luck_v22g G2048_FAKEGPU=1
run d_unset PLAYER_BIN=$N/luck_g1hd G2048_FAKEGPU=1
same d_unset d_live "D unset against live luck_v22g (stand-in)"
run d_big PLAYER_BIN=$N/luck_g1hd G2048_MAXLAMD=1e30 G2048_FAKEGPU=1
same d_big d_live "D 1e30 (gate always open) against live (stand-in)"
run d_2kf PLAYER_BIN=$N/luck_g1hd G2048_MAXLAMD=2000 G2048_FAKEGPU=1
run d_2kc PLAYER_BIN=$N/luck_g1hd G2048_MAXLAMD=2000 PLAYER_FLIGHT=0
same d_2kf d_2kc "D 2000 stand-in against CPU path"
run d_off PLAYER_BIN=$M/bin/luck_v22g G2048_MAXLAM=0 G2048_FAKEGPU=1
for t in d_off d_live; do echo "D 2000 against $t: $(paste -d' ' <(awk '{print $NF}' $N/$t.out) <(awk '{print $NF}' $N/d_2kf.out) | awk '$1!=$2' | wc -l) of 30 game ends differ"; done
echo "live against off: $(paste -d' ' <(awk '{print $NF}' $N/d_off.out) <(awk '{print $NF}' $N/d_live.out) | awk '$1!=$2' | wc -l) of 30 differ"
