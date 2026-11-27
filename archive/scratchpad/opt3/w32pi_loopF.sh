#!/bin/bash
# data agent 2026-11-27 04:50: frontier passes FIRST..LAST (coordinator 04:50: report every 5 passes). For each I: wait for blistF{I-1}.done,
# run pass F{I} (w32pi_Ft.sh), add its line to w32pi_Fsum.txt (w32pi_fsum.py), touch poolF{I}.ready for architecture's loop on GO.
# ALERT (dead over 0.177 or floor over 0.15) ends the loop without a ready marker; STOP touches w32pi/STOP (ends architecture's loop too).
# After the last pass: the split (w32cert.py) and the live-play simulation (w32share.py --sim 4) of that pass.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/w32pi; A=$1; B=$2
cd /home/amipo/workspace/Glass-of-water/g2048
up() { until python3 runs/q.py status | head -1 | grep -q "daemon up"; do sleep 60; done; }
for I in $(seq $A $B); do J=$((I - 1))
  until [ -f $D/blistF$J.done ] || [ -f $D/STOP ]; do sleep 20; done; [ -f $D/STOP ] && { echo "STOP seen before F$I"; exit 0; }
  up; bash runs/qrun.sh data 2 5 --est 120 --value 66 -- bash $S/w32pi_Ft.sh F$I 24 > $S/w32pi_F$I.txt 2>&1
  r=$(python3 $S/w32pi_fsum.py $S $I 2>&1); echo "$r"; v=$(echo "$r" | tail -1)
  case $v in GO) touch $D/poolF$I.ready;; STOP) touch $D/STOP; echo "stop rule met after F$I"; L=$I; break;; *) echo "alert or error after F$I: no ready marker"; L=$I; break;; esac
  L=$I
done
up; bash runs/qrun.sh data 1 4 --est 120 --value 65 -- python3 $S/w32cert.py $D F$L A > $S/w32certF$L.txt 2>&1; grep -E "dead mass|certified|reach 0|32256 to" $S/w32certF$L.txt | cut -c1-300
up; bash runs/qrun.sh data 1 4 --est 300 --value 65 -- python3 $S/w32share.py $D F$L --sim 4 > $S/w32shareF$L.txt 2>&1; grep -E "simulation|moves:|off the|search moves" $S/w32shareF$L.txt | cut -c1-400
