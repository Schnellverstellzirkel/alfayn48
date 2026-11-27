#!/bin/bash
# tshrun.sh (architecture agent, 2026-11-24): G2048_TSHRINK=1 (fit T1/T2 at a new root when a table is 4x its last content; same
# values by construction) against off, on scheduling's re-read client command, 1,000 games, N/luck_mall2 (mallinfo2, T1/T2,
# fast-path contexts and CACHE/SEEN every 30 s). Two rounds interleaved. Bytes: each against round 1 off and its first 300 games against A_base.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sched/mem
cd /home/amipo/workspace/Glass-of-water/g2048; . $D/env.sh; export G2048_MALLSTAT=30
run() { local tag=$1; shift; local CMD=$(cat $D/cmd.txt); CMD=${CMD/OUTFILE/$N/ts_$tag.out}; CMD=${CMD/\/mnt\/steamlibrary\/g2048math\/bin\/luck_fol2/$N/luck_mall2}; CMD=${CMD/ 300 1 4 / 1000 1 4 }
  local t0=$(date +%s); env "$@" bash -c "exec $CMD" > $N/ts_$tag.log 2>&1; local e=$?; local w=$(( $(date +%s) - t0 ))
  local s=DIFFERENT; cmp -s $N/ts_$tag.out $N/ts_off1.out && s=same; local s3=DIFFERENT; head -300 $N/ts_$tag.out | cmp -s - $D/A_base.out && s3=same
  echo "$tag: exit $e, wall $w s, $s bytes as off1, first 300 $s3 as A_base | max RssAnon $(grep -o 'RssAnon [0-9]*' $N/ts_$tag.log | awk '{if ($2 > m) m = $2} END {print m}') MB, max T1/T2 $(grep -o 'T1/T2 [0-9]*' $N/ts_$tag.log | awk '{if ($2 > m) m = $2} END {print m}') MB | last: $(grep mallstat $N/ts_$tag.log | tail -1 | cut -d'|' -f2-)"; }
run off1 X=0; run on1 G2048_TSHRINK=1; run off2 X=0; run on2 G2048_TSHRINK=1
echo "slot exit $(date +%H:%M)"
