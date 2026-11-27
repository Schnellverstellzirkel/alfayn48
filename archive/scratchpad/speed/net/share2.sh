#!/bin/bash
# two shared players at once: what each holds (Rss, Pss, private) and the machine's used memory
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; export RAYON_NUM_THREADS=1
before=$(free -m | awk '/Mem:/ {print $3}')
LUCK=$N/luck_share $N/deep2.sh two_a 24 5 --fold & sleep 1
LUCK=$N/luck_share $N/deep2.sh two_b 24 7 --fold &
sleep 25
for p in $(pgrep -f "luck_share.*two_[ab].out"); do echo "pid $p: $(grep -E '^(Rss|Pss|Private_Clean|Private_Dirty|Shared_Clean)' /proc/$p/smaps_rollup | awk '{printf "%s %.2f GB  ", $1, $2/1048576}')"; done > $N/share2.mem
echo "used memory of the machine: $before MB before, $(free -m | awk '/Mem:/ {print $3}') MB with both" >> $N/share2.mem
wait
