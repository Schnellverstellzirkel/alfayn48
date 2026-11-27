#!/bin/bash
# gap8.sh END_HHMMSS: games per hour of the flight (live build, rung 3 at --cprob 0.05, 64 games) on 2, 4 and 6 of this job's cores, in the order 2 4 6 6 4 2
END=$1; N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; D="--plyempty 0:5,1:5,2:5 --cprob 0.05"
left() { e=$(date -d "$(date +%F) ${END:0:2}:${END:2:2}:${END:4:2}" +%s); echo $(( e - $(date +%s) - 8 )); }
t() { l=$(left); echo $(( l < $1 ? l : $1 )); }
C=($(python3 -c "import os; print(' '.join(map(str, sorted(os.sched_getaffinity(0)))))")); echo "cpus of the job: ${C[*]}" >> $N/gap8.log
for k in 2 4 6 6 4 2; do l=$(left); [ $l -lt 50 ] && { echo "skipped $k cores ($l s left)" >> $N/gap8.log; continue; }
  cp=$(echo ${C[@]:0:$((2 * k))} | tr ' ' ','); [ ${#C[@]} -lt $((2 * k)) ] && { echo "only ${#C[@]} cpus: $k cores skipped" >> $N/gap8.log; continue; }
  LUCK="taskset -c $cp /home/amipo/workspace/Glass-of-water/g2048/target_speed/release/luck" PLY=4 TMO=$(t 80) $N/deep4.sh cores${k}_$RANDOM 64 3 $D --gpuflight 256
done
