#!/bin/bash
# tclient.sh SET CONF GAMES F [ENV=V ...] (architecture agent 2026-11-27 16:30): one card client of the throughput measurement (tdrive.sh), as a
# card job of its own (1 core, as the planner gives every shared-weight client): luck_v43d, seed 1, GAMES games from --first F, cmp with the
# base slice, its card peak every 2 s; one line to $R/SET.res: F start end result peak.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; R=$A/tput; mkdir -p $R
B=$M/traces/base/c_5ba50e4da816_empty_4000_1.out; set=$1 conf=$2 g=$3 f=$4; shift 4
cd /home/amipo/workspace/Glass-of-water/g2048
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do case $v in G2048_QJOB|G2048_GPUW|G2048_GPUCHUNK|G2048_GPUWAIT) ;; *) unset $v;; esac; done
export G2048_ALLOCWAIT=900 G2048_FLIGHTLOG=1
o=$R/${set}_c$f; rm -f $o.out; t0=$(date +%s)
env "$@" PLAYER_CONF=$conf PLAYER_BIN=$M/bin/luck_v43d bash runs/player.sh $g 1 $o.out "" --first $f > $o.run 2>&1 &
pp=$!; peak=0; while kill -0 $pp 2>/dev/null; do
  for c in $(pgrep -P $pp); do m=$(nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader,nounits 2>/dev/null | awk -F', ' -v p=$c '$1 == p {print $2}'); [ -n "$m" ] && [ "$m" -gt "$peak" ] && peak=$m; done; sleep 2; done
wait $pp; t1=$(date +%s)
if [ "$(wc -l < $o.out 2>/dev/null)" = $g ] && sed -n "$((f + 1)),$((f + g))p" $B | cmp -s - $o.out; then r=EQUAL; else r=NOTEQUAL; fi
echo "$f $t0 $t1 $r $peak $(nproc)" >> $R/$set.res
