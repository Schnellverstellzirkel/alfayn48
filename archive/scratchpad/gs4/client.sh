#!/bin/bash
# data agent 2026-11-23: one --gshared client through the planner (merged build luck_merge2), 200 pool games, seed $1.
# Bytes must equal ref_$1 of gs2/two2.sh. Prints time, the share line and host memory peaks.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; O=$S/gs4; cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_BIN=$S/speed/net/luck_merge2
echo "seed $1 env: G2048_GPUW=${G2048_GPUW:-unset} G2048_GPUCHUNK=${G2048_GPUCHUNK:-unset} G2048_GPUWAIT=${G2048_GPUWAIT:-unset} threads ${RAYON_NUM_THREADS:-?} cpus $(taskset -pc $$ | sed 's/.*: //')"
( an=0; fi=0; while :; do for p in $(pgrep -f "$S/speed/net/luck_merge2.* $1 "); do read a f < <(awk '/^RssAnon/{a=$2} /^RssFile/{f=$2} END{print a+0, f+0}' /proc/$p/status 2>/dev/null); [ "${a:-0}" -gt $an ] && an=$a; [ "${f:-0}" -gt $fi ] && fi=$f; done; echo "$((an>>10)) $((fi>>10))" > $O/mem_$1.txt; sleep 2; done ) & mm=$!
t0=$(date +%s); bash runs/player.sh 200 $1 $O/c_$1.out $S/pool_start.bin > $O/c_$1.txt 2>&1; rc=$?
kill $mm; echo "seed $1: exit $rc, $(( $(date +%s) - t0 )) s; host peak anon $(cut -d' ' -f1 $O/mem_$1.txt) MiB, file $(cut -d' ' -f2 $O/mem_$1.txt) MiB"
grep -h "GPUW" $O/c_$1.log | head -2 | sed 's/.*server pid/server pid/'
cmp -s $O/c_$1.out $S/gs2/ref_$1.out && echo "c_$1 = ref_$1: SAME BYTES" || echo "c_$1 against ref_$1: DIFFERENT"
