#!/bin/bash
# graphchk.sh (architecture agent, 2026-11-23): luck_graph = live src + G2048_GRAPH (crate25). Card, alone (runs inside the
# --gpu 2100 slot of gprof_alone.sh). 1) bytes: luck_v23, luck_graph nothing set, luck_graph G2048_GRAPH=1, 100 games of
# entry_28672 seed 7. 2) speed: off, on, off, on, 200 games of seed 43 each; wall and the server line.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf
bash runs/player.sh 100 7 $N/gc_live.out $M/pools/entry_28672.bin > /dev/null 2>&1
PLAYER_BIN=$N/luck_graph bash runs/player.sh 100 7 $N/gc_off.out $M/pools/entry_28672.bin > /dev/null 2>&1
PLAYER_BIN=$N/luck_graph G2048_GRAPH=1 bash runs/player.sh 100 7 $N/gc_on.out $M/pools/entry_28672.bin > /dev/null 2>&1
md5sum $N/gc_live.out $N/gc_off.out $N/gc_on.out | cut -c1-12 | tr '\n' ' '; echo
if cmp -s $N/gc_live.out $N/gc_off.out && cmp -s $N/gc_live.out $N/gc_on.out; then echo "graph check: same bytes (live, off, on)"; else echo "graph check: DIFFERENT"; exit 1; fi
grep -h "gpuflight" $N/gc_on.log | grep -o "G2048_GRAPH[^;|]*"
for r in 1 2; do for a in off on; do t0=$(date +%s.%N)
  if [ $a = on ]; then PLAYER_BIN=$N/luck_graph G2048_GRAPH=1 bash runs/player.sh 200 43 $N/gs_${a}$r.out $M/pools/entry_28672.bin > /dev/null 2>&1
  else PLAYER_BIN=$N/luck_graph bash runs/player.sh 200 43 $N/gs_${a}$r.out $M/pools/entry_28672.bin > /dev/null 2>&1; fi
  echo "speed $a$r: wall $(awk -v a=$t0 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s | $(grep -h "gpuflight" $N/gs_${a}$r.log | grep -o "[0-9.]* s since the GPU was ready, the server busy [0-9.]* s")"; done; done
cmp -s $N/gs_off1.out $N/gs_on1.out && cmp -s $N/gs_off1.out $N/gs_on2.out && echo "speed runs: same bytes" || echo "speed runs: DIFFERENT"
