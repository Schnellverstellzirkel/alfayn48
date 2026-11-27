#!/bin/bash
# mpstrial.sh (architecture agent, 2026-11-23, user approval of 10:45 relayed by the coordinator): NVIDIA MPS against time slicing.
# One planner job that holds the whole card (--gpu 7600). Its own f94 server (repr_gpushare servenet, handle in scratch, not the
# planner's key) and two clients of the live player, 1500 games each from 28672 (seeds 51 and 52), 2 cores each.
# Phases TS1, MPS1, TS2, MPS2. MPS: nvidia-cuda-mps-control -d as our user, pipe and log in scratch; only processes with
# CUDA_MPS_PIPE_DIRECTORY set to that pipe join it. Bytes: each seed must give the same file in all four phases.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
MP=$N/../mps; H=$MP/f94.h; STOP=$MP/f94.stop
# the pipe through a short link: a Unix socket path holds 108 bytes at most, and the scratch path is 124 (10:37 run: the daemon
# could not bind, no client joined, and the MPS phases ran time-sliced)
ln -sfn $MP /tmp/claude-1000/g2048mps; PIPE=/tmp/claude-1000/g2048mps/pipe
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf
CPUS=$(python3 -c "
import os; c=sorted(os.sched_getaffinity(0)); k={}
for x in c: k.setdefault(open(f'/sys/devices/system/cpu/cpu{x}/topology/core_id').read().strip(), []).append(x)
v=list(k.values()); h=len(v)//2; print(','.join(str(x) for g in v[:h] for x in g), ','.join(str(x) for g in v[h:] for x in g))")
read CA CB <<< "$CPUS"; echo "cpus: $CA | $CB"
mps_on() { CUDA_MPS_PIPE_DIRECTORY=$PIPE CUDA_MPS_LOG_DIRECTORY=$MP/log nvidia-cuda-mps-control -d; sleep 1; [ -S $PIPE/control ] || { echo "no MPS control socket"; exit 1; }; echo "mps daemon started $(date +%T)"; }
trap 'touch $STOP; echo quit | CUDA_MPS_PIPE_DIRECTORY=$PIPE nvidia-cuda-mps-control > /dev/null 2>&1; kill $(jobs -p) 2>/dev/null' EXIT
mps_off() { echo quit | CUDA_MPS_PIPE_DIRECTORY=$PIPE nvidia-cuda-mps-control; sleep 3; echo "mps daemon stopped $(date +%T): $(pgrep -u $USER -f nvidia-cuda-mps | wc -l) mps processes left"; }
phase() { local ph=$1 env=(); [ "${ph#MPS}" != "$ph" ] && env=(CUDA_MPS_PIPE_DIRECTORY=$PIPE CUDA_MPS_LOG_DIRECTORY=$MP/log)
  rm -f $H $STOP; env "${env[@]}" target/release/repr_gpushare servenet $M/nets/j11_ema_f94.bin $H $STOP > $MP/srv_$ph.log 2>&1 & SP=$!
  for i in $(seq 120); do [ -s $H ] && break; sleep 1; done; [ -s $H ] || { echo "$ph: no server handle"; kill $SP; return 1; }
  ( while true; do echo "$(date +%s) $(nvidia-smi --query-gpu=utilization.gpu,memory.used --format=csv,noheader,nounits)"; sleep 2; done ) > $MP/smi_$ph.txt & MON=$!
  t0=$(date +%s.%N); CP=""
  for s in 51 52; do c=$CA; [ $s = 52 ] && c=$CB
    env "${env[@]}" G2048_GPUW=$H G2048_GPUCHUNK=131072 G2048_GPUWAIT=300 RAYON_NUM_THREADS=4 taskset -c $c bash runs/player.sh 1500 $s $N/mp_${ph}_$s.out $M/pools/entry_28672.bin > /dev/null 2>&1 & CP="$CP $!"; [ $s = 51 ] && sleep 60; done   # staggered: the load peaks (about 6 GB each) do not meet
  sleep 60; echo "$ph card apps: $(nvidia-smi --query-compute-apps=pid,process_name,used_memory --format=csv,noheader | tr '\n' ' ')"
  if [ "${ph#MPS}" != "$ph" ]; then nvidia-smi --query-compute-apps=process_name --format=csv,noheader | grep -q mps-server || { echo "$ph: no MPS server on the card"; exit 1; }; fi
  set -- $CP; wait $1; tA=$(date +%s); wait $2
  w=$(awk -v a=$t0 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}'); kill $MON
  touch $STOP; wait $SP; rm -f $H $STOP
  u=$(awk -v t=$(awk 'NR==1{print $1+130}' $MP/smi_$ph.txt) -v e=$tA '$1>=t && $1<=e{gsub(",","",$2); s+=$2; n++} END{printf "%.0f%% over %d samples", s/n, n}' $MP/smi_$ph.txt)
  echo "$ph: wall $w s for 3000 games, card use $u (both clients playing) | $(for s in 51 52; do grep -ho "server busy [0-9.]* s" $N/mp_${ph}_$s.log | tr '\n' ' '; grep -ho "[0-9.]* s per game per core" $N/mp_${ph}_$s.log | tr '\n' ' '; done)"; }
phase TS1; mps_on; phase MPS1; mps_off; phase TS2; mps_on; phase MPS2; mps_off
for s in 51 52; do md5sum $N/mp_*_$s.out | cut -c1-12 | tr '\n' ' '; echo; done
ok=1; for s in 51 52; do for ph in MPS1 TS2 MPS2; do cmp -s $N/mp_TS1_$s.out $N/mp_${ph}_$s.out || ok=0; done; done
[ $ok = 1 ] && echo "mps trial: same bytes in all phases" || echo "mps trial: DIFFERENT"
