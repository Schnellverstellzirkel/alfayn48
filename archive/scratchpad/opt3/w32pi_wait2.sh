#!/bin/bash
# data agent 2026-11-27 03:05: w32pi_wait1b.sh for any pass (args: I NFILES): waits for w32pi/blist$((I-1)).done and NFILES files blist$((I-1))_NNN.txt,
# then, only while the planner daemon is up, queues pass A I (w32pi_A2.sh I 24, 6 GB: pass A 1 reached its 4 GB cap (3.58 GB resident plus the page cache of its dumps), value 66) and the reader (w32share.py, 4 GB: it reached its 3 GB cap on pass 1, value 65).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/w32pi; I=$1; N=$2; J=$((I - 1))
cd /home/amipo/workspace/Glass-of-water/g2048
until [ -f $D/blist$J.done ] && [ $(ls $D/blist${J}_*.txt 2>/dev/null | wc -l) -ge $N ] && python3 runs/q.py status 2>/dev/null | head -1 | grep -q "daemon up"; do sleep 60; done
echo "blist$J.done seen $(date +%H:%M)"; ls -la $D/blist${J}_*.txt | awk '{s += $5} END {print NR " files, " s " bytes"}'
bash runs/qrun.sh data 2 6 --est 300 --value 66 -- bash $S/w32pi_A2.sh $I 24 > $S/w32pi_A$I.txt 2>&1; echo "pass A $I ended $(date +%H:%M), exit $?"; tail -25 $S/w32pi_A$I.txt | cut -c1-300
python3 runs/q.py status 2>/dev/null | head -1 | grep -q "daemon up" || { echo "daemon down: no reader queued"; exit 0; }
bash runs/qrun.sh data 1 4 --est 300 --value 65 -- python3 $S/w32share.py $D $I --sim 4 > $S/w32share$I.txt 2>&1; echo "reader ended $(date +%H:%M)"; grep -v "lines$\|\.miss:" $S/w32share$I.txt | cut -c1-400
