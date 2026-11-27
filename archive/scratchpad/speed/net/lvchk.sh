#!/bin/bash
# lvchk.sh UNTIL (architecture agent, 2026-11-23, idea 1 step 1): N/luck_lv = shared src + the level walk (G2048_LEVELWALK=1, crate29).
# Card client of the shared f94 server, live player_live7.conf, 100 games of entry_28672 seed 7, in the order off, on, off, on.
# The four .out files must be the same bytes; wall and CPU seconds of each run from bash's times.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf PLAYER_BIN=$N/luck_lv; P=$M/pools/entry_28672.bin
for r in off1 on1 off2 on2; do
  t0=$(date +%s.%N); c0=$(awk '{print $14+$15+$16+$17}' /proc/$$/stat)
  ( [ ${r%?} = on ] && export G2048_LEVELWALK=1; bash runs/player.sh 100 7 $N/lv_$r.out $P > $N/lv_$r.err 2>&1 )
  t1=$(date +%s.%N); c1=$(awk '{print $14+$15+$16+$17}' /proc/$$/stat)
  echo "$r: wall $(echo "$t1 - $t0" | bc) s, CPU $(( (c1 - c0) / 100 )) s, md5 $(md5sum < $N/lv_$r.out | cut -c1-10), lines $(wc -l < $N/lv_$r.out)"
done
for r in on1 off2 on2; do cmp -s $N/lv_off1.out $N/lv_$r.out && echo "$r = off1 bytes" || echo "$r DIFFERENT from off1"; done
grep -h "requests to the GPU" $N/lv_off1.err $N/lv_on1.err | cut -c1-250
