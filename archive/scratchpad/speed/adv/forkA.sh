#!/bin/bash
# forkA.sh (architecture agent 2026-11-27 16:40, coordinator 16:3x: fork replay for late arms): the chunk proof of luck's existing --follow
# TRACE:OUT:LO mode (scheduling agent 2026-11-23) at LO 31744, seed 1 chunk 0, luck_v43d, one client.
#  1. trace: stack5 from empty with --trace --tracex (each board and its afterstate) and --pstop 31744 (a game stops at the start tile sum
#     + 31744, so the trace holds every board under 31744; the late game is not played). The out of this run is not used.
#  2. follow stack5: --follow trace:control:31744: the moves under 31744 replayed from the trace with the game's own spawn generator (each
#     replayed board checked against the trace), the luck bands under 31744 copied from the cached control's line, the search from the first
#     board at or above 31744 on. Must equal the control's slice (c_5ba50e4da816_empty_4000_1.out lines 1 to 250).
#  3. full stack6 from empty (runs/player_stack6.conf), the reference.  4. follow stack6 from the stack5 trace: must equal 3.
# Each step: wall time, card peak, cmp.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
R=$A/fork; TR=$M/traces/fork/s1; mkdir -p $R $TR; B=$M/traces/base/c_5ba50e4da816_empty_4000_1.out; F=0
cd /home/amipo/workspace/Glass-of-water/g2048
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do case $v in G2048_QJOB|G2048_GPUW|G2048_GPUCHUNK|G2048_GPUWAIT) ;; *) unset $v;; esac; done
export G2048_ALLOCWAIT=900
# step NAME CONF ARGS...: one 250-game chunk on the card, wall time and card peak
step() { local name=$1 conf=$2; shift 2; local o=$R/${name}_c$F t1=$(date +%s); rm -f $o.out
  env PLAYER_CONF=$conf PLAYER_BIN=$M/bin/luck_v43d bash runs/player.sh 250 1 $o.out "" --first $F "$@" > $o.run 2>&1 &
  local pp=$! peak=0 c m; while kill -0 $pp 2>/dev/null; do
    for c in $(pgrep -P $pp); do m=$(nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader,nounits 2>/dev/null | awk -F', ' -v p=$c '$1 == p {print $2}'); [ -n "$m" ] && [ "$m" -gt "$peak" ] && peak=$m; done; sleep 2; done
  wait $pp; local rc=$?; T=$(( $(date +%s) - t1 )); P=$peak; N=$(wc -l < $o.out 2>/dev/null || echo 0); RC=$rc; }
step trace runs/player_stack5.conf --trace $TR/t_c$F.bin --tracex --pstop 31744
ng=$(od -An -v -tu8 -w8 $TR/t_c$F.bin | awk '$1 == 0' | wc -l)
echo "fork: trace stack5 chunk $F: rc $RC, $N games, $T s, card peak $P MiB; trace $(du -m $TR/t_c$F.bin | cut -f1) MiB, $ng games in it ($(date +%H:%M))"
step f5 runs/player_stack5.conf --follow $TR/t_c$F.bin:$B:31744
sed -n "$((F + 1)),$((F + 250))p" $B | cmp -s - $R/f5_c$F.out && r=EQUAL || r="NOT EQUAL"
echo "fork: follow stack5 chunk $F at 31744: $r to the control's slice, rc $RC, $T s, card peak $P MiB; $(grep 'follow:' $R/f5_c$F.out.log $R/f5_c$F.log 2>/dev/null | tail -1 | cut -c1-120) ($(date +%H:%M))"
step full6 runs/player_stack6.conf
echo "fork: full stack6 chunk $F from empty: rc $RC, $N games, $T s, card peak $P MiB; against the stack5 control: $(sed -n "$((F + 1)),$((F + 250))p" $B | cmp - $R/full6_c$F.out > /dev/null 2>&1 && echo same bytes || echo "$(sed -n "$((F + 1)),$((F + 250))p" $B | diff - $R/full6_c$F.out | grep -c '^>') game lines differ") ($(date +%H:%M))"
step f6 runs/player_stack6.conf --follow $TR/t_c$F.bin:$B:31744
cmp -s $R/full6_c$F.out $R/f6_c$F.out && r=EQUAL || r="NOT EQUAL ($(diff $R/full6_c$F.out $R/f6_c$F.out | grep -c '^>') lines)"
echo "fork: follow stack6 chunk $F at 31744: $r to the full stack6 run, rc $RC, $T s, card peak $P MiB ($(date +%H:%M))"
echo "fork: done ($(date +%H:%M))"
