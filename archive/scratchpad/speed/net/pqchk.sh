#!/bin/bash
# pqchk.sh UNTIL (architecture agent, 2026-11-23, coordinator's 21%): N/luck_pq = shared src + G2048_LUCKPQ (luck's spawn probability in the
# search's f32 form). Card client, live player_live7.conf, 600 games of entry_28672 seed 41 (perfcl's games): off, on (under perf), off, on.
# Every .out must equal perfcl's pc.out (luck_v23). Wall from the log's "since the GPU was ready" and the slot clock.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
export DEBUGINFOD_URLS=; cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf PLAYER_BIN=$N/luck_pq; P=$M/pools/entry_28672.bin
for r in off1 on1 off2 on2; do t0=$(date +%s)
  if [ $r = on1 ]; then G2048_LUCKPQ=1 perf record -F 499 -e cpu-clock:u -o $N/perfpq.data -- bash runs/player.sh 600 41 $N/pq_$r.out $P > /dev/null 2>&1
  elif [ ${r%?} = on ]; then G2048_LUCKPQ=1 bash runs/player.sh 600 41 $N/pq_$r.out $P > /dev/null 2>&1
  else bash runs/player.sh 600 41 $N/pq_$r.out $P > /dev/null 2>&1; fi
  echo "$r: wall $(( $(date +%s) - t0 )) s | $(grep -h "requests to the GPU" $N/pq_$r.log | cut -c1-200) | $(cmp -s $N/pq_$r.out $N/pc.out && echo 'same bytes as perfcl' || echo 'DIFFERENT from perfcl')"
done
perf report -i $N/perfpq.data --no-children --sort symbol --stdio 2>/dev/null | grep -v "^#" | grep -v "^$" | head -8 | cut -c1-120
