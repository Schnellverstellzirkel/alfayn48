#!/bin/bash
# scheduling agent, 2026-11-24 morning: what a follow client holds in RAM, with glibc malloc knobs (same binary, same bytes)
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sched/mem
cd /home/amipo/workspace/Glass-of-water/g2048; . $D/env.sh
CMD=$(cat $D/cmd.txt)
run() { local tag=$1; shift; local out=$D/$tag.out; rm -f $out $D/$tag.trace
  ( env "$@" bash -c "exec ${CMD/OUTFILE/$out}" > $D/$tag.log 2>&1 ) & local sh=$!; local t0=$(date +%s)
  while kill -0 $sh 2>/dev/null; do for p in $(pgrep -f "luck_fol2 .*$out"); do echo "$(( $(date +%s) - t0 )) $(awk '/^Pss_Anon/{a=$2} /^Rss/{r=$2} END{print a, r}' /proc/$p/smaps_rollup 2>/dev/null)" >> $D/$tag.trace; done; sleep 5; done
  wait $sh; echo "$tag: exit $? wall $(( $(date +%s) - t0 )) s, $(wc -l < $out) lines, peak anon $(sort -k2 -n $D/$tag.trace | tail -1 | awk '{print int($2/1024)}') MB $(date +%H:%M)"; }
run A_base X=0
run B_arena2 MALLOC_ARENA_MAX=2
run C_arena2_mmap MALLOC_ARENA_MAX=2 MALLOC_MMAP_THRESHOLD_=262144 MALLOC_TRIM_THRESHOLD_=33554432
for t in B_arena2 C_arena2_mmap; do cmp -s $D/A_base.out $D/$t.out && echo "$t: same bytes as A" || echo "$t: DIFFERENT bytes"; done
