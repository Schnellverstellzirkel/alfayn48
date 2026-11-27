#!/bin/bash
# tdrive.sh (architecture agent 2026-11-27 16:30, coordinator 16:08 point 3): the throughput sets, one after another; each client is its own card
# job (tclient.sh, 1 core, value 55), as the arm's clients run. Per set: EQUAL count, the stagger of the starts, wall from the first start to the
# last end, games per hour, card use (nvidia-smi every 5 s from the first start), client peaks.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; R=$A/tput; mkdir -p $R
cd /home/amipo/workspace/Glass-of-water/g2048; for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do unset $v; done
sed 's/^FLIGHT=256 /FLIGHT=512 /' runs/player_stack5.conf > $R/player_stack5_f512.conf; grep -q "^FLIGHT=512 " $R/player_stack5_f512.conf || { echo "tdrive: no FLIGHT=512 conf"; exit 3; }
# set NAME CONF GAMES GPU "F1 F2 ..." [ENV=V ...]
run_set() { local name=$1 conf=$2 g=$3 gpu=$4 fs=$5; shift 5; local k=0 f; rm -f $R/$name.res
  for f in $fs; do k=$((k + 1)); setsid nohup runs/qrun.sh speed 1 6 --gpu $gpu --gshared f94:5800 --shared f94:6 --value 55 --est 1200 -- bash $A/tclient.sh $name $conf $g $f "$@" > $R/${name}_c$f.q 2>&1 < /dev/null & done
  local us=0 un=0 u; until [ "$(cat $R/$name.res 2>/dev/null | wc -l)" -ge $k ]; do
    if pgrep -f "tclient.sh $name " > /dev/null && [ -n "$(ls $R/${name}_c*.run 2>/dev/null)" ]; then u=$(nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits | head -1); us=$((us + u)); un=$((un + 1)); fi; sleep 5; done
  awk -v name="$name" -v g=$g -v cu=$(( un > 0 ? us / un : 0 )) -v env="$*" '{ if (min0 == "" || $2 < min0) min0 = $2; if ($2 > max0) max0 = $2; if ($3 > max1) max1 = $3; if ($4 == "EQUAL") eq++; n++; if ($5 > pk) pk = $5; ts = ts " " ($3 - $2) }
    END { w = max1 - min0; printf "tdrive: %s %s: %d client(s) x %d games, %d of %d EQUAL; starts within %d s; wall %d s (client times%s s); %d games/h; card use mean %d%%; client peak %d MiB (%s)\n", name, env, n, g, eq, n, max0 - min0, w, ts, n * g * 3600 / w, cu, pk, strftime("%H:%M") }' $R/$name.res; }
C=runs/player_stack5.conf
run_set one1 $C 250 930 "0"
run_set two1 $C 250 930 "0 250"
run_set one512 $R/player_stack5_f512.conf 500 930 "0"
run_set two512 $R/player_stack5_f512.conf 500 930 "0 500"
run_set one64k $C 250 600 "0" G2048_GPUCHUNK=65536
run_set three64k $C 250 600 "0 250 500" G2048_GPUCHUNK=65536
echo "tdrive: done ($(date +%H:%M))"
