#!/bin/bash
# cmem.sh (architecture agent, 2026-11-24): card memory of one live v25 client (runs/player.conf, no env) at the default part
# size (2^18) and at G2048_GPUCHUNK=65536 and 32768. 500 games of split28672 seed 51 each, bytes against pf1_A, peak card memory
# of the luck process sampled each second with nvidia-smi.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN G2048_LEV PLAYER_CONF; P=$M/pools/own/split28672.bin
c=$(taskset -pc $$ | awk -F': ' '{print $2}' | tr ',-' '  ' | awk '{print $1}'); pair=$(cat /sys/devices/system/cpu/cpu$c/topology/thread_siblings_list)
for ch in 262144 65536 32768; do
  t0=$(date +%s); env G2048_GPUCHUNK=$ch taskset -c $pair bash runs/player.sh 500 51 $N/cmem_$ch.out $P > /dev/null 2>&1 & pp=$!; peak=0
  while kill -0 $pp 2>/dev/null; do lp=$(pgrep -P $(pgrep -P $pp | head -1) 2>/dev/null | head -1); for q in $(pgrep -f "cmem_$ch.out" ); do m=$(nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader,nounits | awk -F', ' -v p=$q '$1==p {print $2}'); [ -n "$m" ] && [ "$m" -gt "$peak" ] && peak=$m; done; sleep 1; done
  cmp -s $N/pf1_A.out $N/cmem_$ch.out && b="same bytes as pf1_A" || b="DIFFERENT"
  echo "chunk $ch: $(( $(date +%s) - t0 )) s, peak card memory $peak MiB, $b, $(grep -o '[0-9.]* s since the GPU was ready, the server busy [0-9.]* s' $N/cmem_$ch.log)"
done
echo "slot exit $(date +%H:%M)"
