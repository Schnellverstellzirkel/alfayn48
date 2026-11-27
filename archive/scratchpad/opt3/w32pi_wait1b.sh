#!/bin/bash
# data agent 2026-11-27 01:10 (w32pi_wait1.sh with the coordinator's values: pass A 1 at value 66, under the stack5 headline clients at 67; the reader at 65). From 01:05: waits for architecture's w32pi/blist0.done (11 files blist0_NNN.txt), then, only while the planner daemon is up,
# queues pass A 1 (w32pi_A2.sh 1 24: gain and board dumps, pool1 files for BLIST batch 1) and the share and stretch reader (w32share.py).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/w32pi
cd /home/amipo/workspace/Glass-of-water/g2048
until [ -f $D/blist0.done ] && [ $(ls $D/blist0_*.txt 2>/dev/null | wc -l) -ge 11 ] && python3 runs/q.py status 2>/dev/null | head -1 | grep -q "daemon up"; do sleep 60; done
echo "blist0.done seen $(date +%H:%M)"; ls -la $D/blist0_*.txt | awk '{s += $5} END {print NR " files, " s " bytes"}'
bash runs/qrun.sh data 2 4 --est 300 --value 66 -- bash $S/w32pi_A2.sh 1 24 > $S/w32pi_A1.txt 2>&1; echo "pass A 1 ended $(date +%H:%M), exit $?"; tail -25 $S/w32pi_A1.txt | cut -c1-300
python3 runs/q.py status 2>/dev/null | head -1 | grep -q "daemon up" || { echo "daemon down: no reader queued"; exit 0; }
bash runs/qrun.sh data 1 3 --est 300 --value 65 -- python3 $S/w32share.py $D 1 --sim 4 > $S/w32share1.txt 2>&1; echo "reader ended $(date +%H:%M)"; grep -v "lines$" $S/w32share1.txt | cut -c1-400
