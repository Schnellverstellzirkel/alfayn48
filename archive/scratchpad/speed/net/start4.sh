#!/bin/bash
# start4.sh: the whole player on 1 game (CPU path); every 0.25 s the main thread's state, wchan, CPU ticks and bytes read, until the game threads start
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
PLAYER_FLIGHT=0 PLAYER_BIN=target_speed/release/luck bash runs/player.sh 1 31 $N/start4.out $M/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 > /dev/null 2>&1 &
t0=$(date +%s.%N); P=""; : > $N/start4.trace
for i in $(seq 1 160); do sleep 0.25
  [ -z "$P" ] && P=$(pgrep -n -x luck)
  [ -z "$P" ] && continue
  [ -d /proc/$P ] || break
  echo "$(echo "$(date +%s.%N) - $t0" | bc | cut -c1-5) $(awk '{print $3, $14+$15}' /proc/$P/stat) $(cat /proc/$P/wchan) thr $(ls /proc/$P/task | wc -l) rd_MB $(( $(grep read_bytes /proc/$P/io | awk '{print $2}') >> 20 )) rss_MB $(( $(grep VmRSS /proc/$P/status | awk '{print $2}') >> 10 ))" >> $N/start4.trace
done; wait
