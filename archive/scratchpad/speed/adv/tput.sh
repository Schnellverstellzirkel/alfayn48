#!/bin/bash
# tput.sh (architecture agent 2026-11-27 16:25, coordinator 16:08 point 3): what cuts the time of a from-empty arm (5 seeds x 4,000 games against
# cached controls) with byte-equal play. luck_v43d, runs/player_stack5.conf, empty seed 1, every output compared with its slice of the seed-1 base.
# Sets run one after another; inside a set the clients run at once. Card use from nvidia-smi every 2 s, peaks per client, games per hour =
# all games of the set / the set's wall time. The job holds 3 cores, so set 1 also reads the threads question (one client with 3 cores free;
# the seed proof's chunks ran with 1 to 2).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; R=$A/tput; mkdir -p $R
B=$M/traces/base/c_5ba50e4da816_empty_4000_1.out
cd /home/amipo/workspace/Glass-of-water/g2048
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do case $v in G2048_QJOB|G2048_GPUW|G2048_GPUCHUNK|G2048_GPUWAIT) ;; *) unset $v;; esac; done
export G2048_ALLOCWAIT=900 G2048_FLIGHTLOG=1
sed 's/^FLIGHT=256 /FLIGHT=512 /' runs/player_stack5.conf > $R/player_stack5_f512.conf; grep -q "^FLIGHT=512 " $R/player_stack5_f512.conf || { echo "tput: no FLIGHT=512 conf"; exit 3; }
# set NAME CONF GAMES F1 [F2 ...]
set_run() { local name=$1 conf=$2 g=$3; shift 3; local t0=$(date +%s) pids="" f
  for f in "$@"; do rm -f $R/${name}_c$f.out
    env $EXTRA PLAYER_CONF=$conf PLAYER_BIN=$M/bin/luck_v43d bash runs/player.sh $g 1 $R/${name}_c$f.out "" --first $f > $R/${name}_c$f.run 2>&1 &
    pids="$pids $!"; echo "$! $f" >> $R/${name}.pids; done
  local us=0 un=0 u; declare -A peak; while pgrep -f "$R/${name}_c" > /dev/null; do
    u=$(nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits 2>/dev/null | head -1); [ -n "$u" ] && { us=$((us + u)); un=$((un + 1)); }
    while read -r p m; do [ -n "$m" ] && [ "$m" -gt "${peak[$p]:-0}" ] && peak[$p]=$m; done < <(nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader,nounits 2>/dev/null | tr -d ',')
    sleep 2; done
  wait; local wall=$(( $(date +%s) - t0 )) eq=0 n=0 times="" pk=0 k
  for f in "$@"; do n=$((n + 1)); [ "$(wc -l < $R/${name}_c$f.out 2>/dev/null)" = $g ] && sed -n "$((f + 1)),$((f + g))p" $B | cmp -s - $R/${name}_c$f.out && eq=$((eq + 1))
    times="$times $(stat -c %Y $R/${name}_c$f.out 2>/dev/null | awk -v t=$t0 '{print $1 - t}')"; done
  for k in "${!peak[@]}"; do [ "${peak[$k]}" -lt 5000 ] && [ "${peak[$k]}" -gt "$pk" ] && pk=${peak[$k]}; done
  local games=$(( g * $# ))
  echo "tput: $name ($EXTRA): $# client(s) x $g games: $eq of $n EQUAL; wall $wall s (clients end at$times s); $(( games * 3600 / wall )) games/h; card use mean $(( un > 0 ? us / un : 0 ))%; client peak $pk MiB; flights split $(grep -h 'flights split' $R/${name}_c*.log 2>/dev/null | tail -1 | grep -o '^flightlog: [0-9]*' | grep -o '[0-9]*$') ($(date +%H:%M))"; }
# the card holds 7776 MiB beside the display; the f94 server 5726, so about 2050 MiB for clients: two clients of about 680 MiB fit, a third
# does not; G2048_GPUCHUNK=65536 halves the part, so the hash table and the move lists (about 450 of the 680) halve and three fit
C=runs/player_stack5.conf; EXTRA=""
set_run one1 $C 250 0
set_run two1 $C 250 0 250
set_run one512 $R/player_stack5_f512.conf 500 0
set_run two512 $R/player_stack5_f512.conf 500 0 500
EXTRA="G2048_GPUCHUNK=65536"
set_run one64k $C 250 0
set_run three64k $C 250 0 250 500
echo "tput: done ($(date +%H:%M))"
