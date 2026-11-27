#!/bin/bash
# data agent 2026-11-27 04:45: frontier pass loop step (args: I). Waits for blistF{I-1}.done, then runs frontier pass F{I} (w32pi_F.sh),
# the split (w32cert.py, one-step dead mass by chooser and band, strict certificates) and the live-play simulation (w32share.py --sim),
# then touches w32pi/poolF{I}.ready for architecture's batch unless the frontier is empty or w32pi/STOP exists.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/w32pi; I=$1; J=$((I - 1))
cd /home/amipo/workspace/Glass-of-water/g2048
up() { until python3 runs/q.py status | head -1 | grep -q "daemon up"; do sleep 60; done; }
until [ -f $D/blistF$J.done ] || [ -f $D/STOP ]; do sleep 20; done; [ -f $D/STOP ] && { echo "STOP seen"; exit 0; }
echo "blistF$J.done seen $(date +%H:%M), $(ls $D/blistF${J}_*.txt | wc -l) files"
up; bash runs/qrun.sh data 2 5 --est 120 --value 66 -- bash $S/w32pi_F.sh F$I 24 > $S/w32pi_F$I.txt 2>&1
echo "pass F$I ended $(date +%H:%M)"; grep -E "frontier|closure|clean|KB|panicked" $S/w32pi_F$I.txt | cut -c1-600
n=$(ls $D/poolF${I}_*.bin 2>/dev/null | wc -l)
if [ $n -gt 0 ] && [ ! -f $D/STOP ]; then touch $D/poolF$I.ready; echo "poolF$I.ready touched ($n files)"; fi
up; bash runs/qrun.sh data 1 4 --est 120 --value 65 -- python3 $S/w32cert.py $D F$I A > $S/w32certF$I.txt 2>&1; echo "split ended $(date +%H:%M)"; cat $S/w32certF$I.txt | cut -c1-300
up; bash runs/qrun.sh data 1 4 --est 300 --value 65 -- python3 $S/w32share.py $D F$I --sim 4 > $S/w32shareF$I.txt 2>&1; echo "reader ended $(date +%H:%M)"; grep -E "simulation|moves:|off the|search moves" $S/w32shareF$I.txt | cut -c1-400
