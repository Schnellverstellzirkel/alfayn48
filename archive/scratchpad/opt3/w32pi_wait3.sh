#!/bin/bash
# data agent 2026-11-27 03:20: as w32pi_wait2.sh (args: I NFILES) with pass A on repr_freesolve14 FREE_UNKSTRICT=1 (w32pi_A3.sh, 6 GB, value 66),
# then the share and stretch reader (w32share.py, 4 GB, value 65) and the dead-mass and certificate split (w32cert.py, 4 GB, value 65).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/w32pi; I=$1; N=$2; J=$((I - 1))
cd /home/amipo/workspace/Glass-of-water/g2048
until [ -f $D/blist$J.done ] && [ $(ls $D/blist${J}_*.txt 2>/dev/null | wc -l) -ge $N ] && python3 runs/q.py status 2>/dev/null | head -1 | grep -q "daemon up"; do sleep 60; done
echo "blist$J.done seen $(date +%H:%M)"; ls -la $D/blist${J}_*.txt | awk '{s += $5} END {print NR " files, " s " bytes"}'
bash runs/qrun.sh data 2 6 --est 300 --value 66 -- bash $S/w32pi_A3.sh $I 24 > $S/w32pi_A$I.txt 2>&1; echo "pass A $I ended $(date +%H:%M), exit $?"; tail -25 $S/w32pi_A$I.txt | cut -c1-300
python3 runs/q.py status 2>/dev/null | head -1 | grep -q "daemon up" || { echo "daemon down: no reader queued"; exit 0; }
bash runs/qrun.sh data 1 4 --est 300 --value 65 -- python3 $S/w32share.py $D $I --sim 4 > $S/w32share$I.txt 2>&1; echo "reader ended $(date +%H:%M)"; grep -v "lines$\|\.miss:" $S/w32share$I.txt | cut -c1-400
python3 runs/q.py status 2>/dev/null | head -1 | grep -q "daemon up" || { echo "daemon down: no split queued"; exit 0; }
bash runs/qrun.sh data 1 4 --est 300 --value 65 -- python3 $S/w32cert.py $D $I A > $S/w32cert$I.txt 2>&1; echo "split ended $(date +%H:%M)"; grep -v "^chunk" $S/w32cert$I.txt | cut -c1-330
