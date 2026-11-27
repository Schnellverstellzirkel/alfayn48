#!/bin/bash
# sandbox test of planner version 2 (aging, fast lane, benchmark window, reload). Jobs are sleeps: no CPU is used.
# Only the sandbox daemon (its own PID file) is stopped here. Nothing is killed by name.
S=$(dirname $0); export G2048_Q=$S/qtest2; QP=${1:-$S/q2.py}; rm -rf $G2048_Q; mkdir -p $G2048_Q
export G2048_Q_AGE=3 G2048_Q_SHORT=3 G2048_Q_QUIET=4 G2048_Q_EVERY=8
(nohup setsid python3 $QP daemon >> $G2048_Q/daemon.log 2>&1 &); sleep 0.5
w() { n=0; for f in "$@"; do until [ -e $G2048_Q/done/$f ]; do sleep 0.05; n=$((n+1)); [ $n -gt 900 ] && { echo "TIMEOUT waiting for $f"; return; }; done; done; }
add() { python3 $QP add "$@" > /dev/null; }
el() { echo "$(date +%s.%N) - $T0" | bc | cut -c1-5; }
echo "== 1. fast lane: every core given out, a short job starts at once"
T0=$(date +%s.%N); add la --cores 4 --smt --ram 1 --mark -- sleep 3; add lb --cores 4 --ram 1 --mark -- sleep 3
add s1 --cores 2 --smt --ram 1 --short --mark -- sleep 0.5; w s1; echo "   short job done after $(el) s (0.5 s job), code $(cat $G2048_Q/done/s1)"
add s2 --cores 1 --ram 1 --short --mark -- sleep 30; w s2; echo "   short job over its limit: code $(cat $G2048_Q/done/s2) after $(el) s (124 expected at about 3.6 s)"
w la lb
echo "== 2. aging: an 8-core job against two streams of 4-core jobs"
T0=$(date +%s.%N); add a1 --cores 4 --ram 1 --mark -- sleep 2; add b1 --cores 4 --ram 1 --mark -- sleep 3
add big --cores 8 --smt --ram 1 --mark -- sleep 1
( for k in 2 3 4 5 6; do w a$((k-1)); add a$k --cores 4 --ram 1 --mark -- sleep 2; done ) &
( for k in 2 3 4; do w b$((k-1)); add b$k --cores 4 --ram 1 --mark -- sleep 3; done ) &
w big; echo "   8-core job done after $(el) s (without aging: after both streams end, 12 s or more)"; wait; w a6 b4
echo "== 3. benchmark window: the other job is frozen and resumed"
T0=$(date +%s.%N); add tick --cores 2 --ram 1 --mark -- bash -c "for i in \$(seq 1 50); do date +%s.%N >> $G2048_Q/tick.log; sleep 0.1; done"
sleep 1; add q1 --cores 8 --ram 1 --quiet --mark -- sleep 1.5; w q1; echo "   benchmark job done after $(el) s, code $(cat $G2048_Q/done/q1)"
add q2 --cores 8 --ram 1 --quiet --mark -- sleep 30; add n1 --cores 1 --ram 1 --mark -- sleep 0.2
w tick; awk 'NR>1 { d=$1-p; if (d>0.5) printf "   the ticking job stood still for %.2f s\n", d } {p=$1}' $G2048_Q/tick.log
w q2; echo "   second window: opened $(grep -c 'benchmark window: froze' $G2048_Q/daemon.log) times in all, code $(cat $G2048_Q/done/q2) (124: over its limit) after $(el) s"; w n1
echo "== 4. reload keeps the exit code of a running job"
add r1 --cores 1 --ram 1 --mark -- bash -c 'sleep 2; exit 9'; sleep 0.5; python3 $QP reload; w r1; echo "   code $(cat $G2048_Q/done/r1) (9 expected)"
echo "== 5. the sandbox daemon is killed inside a window: the watchdog resumes the job"
sleep 6; add tick2 --cores 2 --ram 1 --mark -- bash -c "for i in \$(seq 1 120); do date +%s.%N >> $G2048_Q/tick2.log; sleep 0.1; done"; sleep 0.5
add q3 --cores 8 --ram 1 --quiet --mark -- sleep 60; sleep 1; D=$(cat $G2048_Q/daemon.lock); kill -9 $D; sleep 16
awk 'NR>1 { d=$1-p; if (d>0.5) printf "   the ticking job stood still for %.2f s (limit 4 + 10)\n", d } {p=$1}' $G2048_Q/tick2.log; echo "   ticks written: $(wc -l < $G2048_Q/tick2.log)"
grep -E "window|reload|starts" $G2048_Q/daemon.log | cut -c1-110
