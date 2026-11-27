#!/bin/bash
# sandbox test of the planner: G2048_Q points to a scratch state directory
S=$(dirname $0); export G2048_Q=$S/qtest; QP=${1:-$S/q_new.py}; rm -rf $G2048_Q; mkdir -p $G2048_Q
(nohup setsid python3 $QP daemon >> $G2048_Q/daemon.log 2>&1 &); sleep 0.5
w() { n=0; for f in "$@"; do until [ -e $G2048_Q/done/$f ]; do sleep 0.05; n=$((n+1)); [ $n -gt 600 ] && { echo TIMEOUT; return; }; done; done; }
t0=$(date +%s.%N); python3 $QP add t1 --cores 1 --ram 1 --mark --out $G2048_Q/t1.out -- bash -c 'echo hello; sleep 1' > /dev/null; w t1
t1=$(date +%s.%N); echo "1 s job took $(echo "$t1 - $t0" | bc) s, code $(cat $G2048_Q/done/t1), out: $(cat $G2048_Q/t1.out)"
python3 $QP add t2 --cores 1 --ram 1 --mark -- bash -c 'exit 7' >/dev/null; w t2; echo "t2 code $(cat $G2048_Q/done/t2) (7 expected)"
t0=$(date +%s.%N); for k in a b c; do python3 $QP add p$k --cores 4 --ram 1 --mark -- sleep 1 > /dev/null; done; w pa pb pc
t1=$(date +%s.%N); echo "three 1 s jobs of 4 cores took $(echo "$t1 - $t0" | bc) s (ideal 2.0)"
python3 $QP add g1 --cores 1 --ram 1 --gpu 100 --mark -- sleep 1 > /dev/null; w g1; echo "gpu job code $(cat $G2048_Q/done/g1)"
python3 $QP add c1 --cores 1 --ram 1 --mark -- sleep 30 > /dev/null; sleep 0.5; python3 $QP cancel c1 > /dev/null; w c1; echo "cancelled running job code $(cat $G2048_Q/done/c1)"
cut -c1-130 $G2048_Q/daemon.log | tail -14
D=$(cat $G2048_Q/daemon.lock); sleep 3; echo "daemon cpu time: $(ps -o cputime= -p $D)"; kill $D
