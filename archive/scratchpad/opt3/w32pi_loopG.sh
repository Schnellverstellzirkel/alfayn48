#!/bin/bash
# data agent 2026-11-27 05:25: frontier passes FIRST..LAST under the coordinator's rules of 05:20. For each I: wait for blistF{I-1}.done,
# run pass F{I} at the floor in w32pi/floorF; if its floor mass passes 0.12 at 2^-24, switch to 2^-25 and run the pass again. ALERT (dead
# over 0.177 or floor over 0.15) ends the loop with no ready marker. Otherwise touch poolF{I}.ready, then simulate live play (w32share.py
# --sim 4) for the run length. Stop (touch w32pi/STOP) when unknown is under 0.01, when two passes in a row grow the run length by less than
# 10%, or after F30. Lines in w32pi_Fsum.txt and w32pi_Frun.txt. After the last pass: the split of that pass.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/w32pi; A=$1; B=$2
cd /home/amipo/workspace/Glass-of-water/g2048
up() { until python3 runs/q.py status | head -1 | grep -q "daemon up"; do sleep 60; done; }
for I in $(seq $A $B); do J=$((I - 1)); L=$I
  until [ -f $D/blistF$J.done ] || [ -f $D/STOP ]; do sleep 20; done; [ -f $D/STOP ] && { echo "STOP seen before F$I"; exit 0; }
  F=$(cat $D/floorF); up; bash runs/qrun.sh data 2 5 --est 120 --value 66 -- bash $S/w32pi_Ft.sh F$I $F > $S/w32pi_F$I.txt 2>&1
  r=$(python3 $S/w32pi_fsum2.py $S $I 2>&1); echo "$r (floor 2^-$F)"; v=$(echo "$r" | tail -1)
  fl=$(echo "$r" | head -1 | awk '{print $7}')
  if [ "$F" = 24 ] && [ "$v" = GO ] && python3 -c "import sys; sys.exit(0 if $fl > 0.12 else 1)"; then
    echo 25 > $D/floorF; F=25; echo "floor $fl over 0.12: F$I again at 2^-25"; rm -f $D/poolF${I}_*.bin
    up; bash runs/qrun.sh data 2 6 --est 180 --value 66 -- bash $S/w32pi_Ft.sh F$I 25 > $S/w32pi_F$I.txt 2>&1
    r=$(python3 $S/w32pi_fsum2.py $S $I 2>&1); echo "$r (floor 2^-25)"; v=$(echo "$r" | tail -1); fi
  case $v in GO) touch $D/poolF$I.ready;; STOP) touch $D/STOP; echo "stop after F$I (unknown under 0.01 or empty frontier)"; break;; *) echo "alert or error after F$I: no ready marker"; break;; esac
  up; bash runs/qrun.sh data 1 4 --est 120 --value 65 -- python3 $S/w32share.py $D F$I --sim 4 > $S/w32shareF$I.txt 2>&1
  rl=$(grep -oP "moves a game mean \K[\d.]+" $S/w32shareF$I.txt); echo "F$I run length $rl"; echo "F$I $rl" >> $S/w32pi_Frun.txt
  if python3 - $S/w32pi_Frun.txt <<'PY'
import sys
h = {}; [h.__setitem__(int(l.split()[0][1:]), float(l.split()[1])) for l in open(sys.argv[1]) if l.strip()]
k = sorted(h); g = [h[k[i]] / h[k[i - 1]] - 1 for i in range(1, len(k)) if k[i] == k[i - 1] + 1]
print('run length growth by pass:', ' '.join(f'{x:+.3f}' for x in g)); sys.exit(0 if len(g) >= 2 and g[-1] < 0.1 and g[-2] < 0.1 else 1)
PY
  then touch $D/STOP; echo "stop after F$I: two passes in a row grew the run length by less than 10%"; break; fi
  [ $I -ge 30 ] && { touch $D/STOP; echo "stop at F30"; break; }
done
up; bash runs/qrun.sh data 1 4 --est 120 --value 65 -- python3 $S/w32cert.py $D F$L A > $S/w32certF$L.txt 2>&1; grep -E "dead mass|certified|32256 to" $S/w32certF$L.txt | cut -c1-300
