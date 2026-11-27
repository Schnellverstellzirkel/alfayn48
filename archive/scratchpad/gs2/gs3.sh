#!/bin/bash
# data agent 2026-11-23: does sharing one card copy of f94 gain more than 1.25x on 6 cores? Also the first run of
# runs/gpuw_server.sh, and host memory of the server and of each client.
# one6:   one job on all 12 threads, own weights, seeds 30001 then 30002 (games/s baseline on 6 cores)
# two6:   two clients at once, 6 threads each, shared weights, seeds 30001 and 30002
# three6: three clients at once, 4 threads each, shared weights, seeds 30001, 30002, 30003
# Bytes of 30001 and 30002 must equal ref_30001 and ref_30002 of two2.sh.
P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/gs2; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_BIN=$P/luck_gs2 GPUW_BIN=$P/repr_gpushare
C=($(python3 -c "import os; print(' '.join(map(str, sorted(os.sched_getaffinity(0)))))")); N=${#C[@]}; ALL=$(echo ${C[*]} | tr ' ' ,)
part() { echo ${C[@]:$(($1*N/$2)):$((N/$2))} | tr ' ' ,; }
O=$P/g3; mkdir -p $O; : > $O/smi.txt; : > $O/mem.txt
nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader -l 2 >> $O/smi.txt & sm=$!
mark() { echo "--- $1 $(date +%s)" >> $O/smi.txt; echo "--- $1" >> $O/mem.txt; }
# host memory every 2 s: each luck process (anon and file pages, kB) and the server unit's cgroup
( while :; do for p in $(pgrep -f "$P/luck_gs2"); do awk -v p=$p '/^RssAnon|^RssFile/{printf "%s %s %s ", p, $1, $2} END{print ""}' /proc/$p/status 2>/dev/null; done >> $O/mem.txt
  cg=$(systemctl --user show -p ControlGroup --value g2048-gpuw-f94.service 2>/dev/null); [ -n "$cg" ] && f=/sys/fs/cgroup$cg && [ -r $f/memory.current ] && echo "server cur $(($(cat $f/memory.current)>>20)) MiB peak $(($(cat $f/memory.peak 2>/dev/null || echo 0)>>20)) MiB" >> $O/mem.txt
  sleep 2; done ) & mm=$!
play() { local t0=$(date +%s.%N); RAYON_NUM_THREADS=$4 taskset -c $3 bash runs/player.sh 200 $2 $O/$1_$2.out $S/pool_start.bin > $O/$1_$2.txt 2>&1
  echo "$1 seed $2: $(echo "$(date +%s.%N) - $t0" | bc | cut -d. -f1) s on cpus $3; $(grep -h 'GPUW' $O/$1_$2.log 2>/dev/null | head -1 | sed 's/.*server pid/server pid/')"; }
same() { cmp -s $O/$1.out $P/$2.out && echo "$1 = $2: SAME BYTES" || echo "$1 against $2: DIFFERENT"; }
mark one6; t0=$(date +%s); play one6 30001 $ALL $N; play one6 30002 $ALL $N; echo "one6: wall $(( $(date +%s) - t0 )) s for 400 games"
same one6_30001 ref_30001; same one6_30002 ref_30002
mark start; runs/gpuw_server.sh start f94; echo "start exit $?"; t1=$(date +%s.%N); for i in $(seq 600); do [ "$(runs/gpuw_server.sh status f94)" = ready ] && break; sleep 0.2; done; echo "server $(runs/gpuw_server.sh status f94) after $(echo "$(date +%s.%N) - $t1" | bc | cut -c1-4) s"
export G2048_GPUW=$(runs/gpuw_server.sh path f94) G2048_GPUCHUNK=131072 G2048_GPUWAIT=120
mark two6; t0=$(date +%s); play two6 30001 $(part 0 2) $((N/2)) & a=$!; play two6 30002 $(part 1 2) $((N/2)) & b=$!; wait $a $b
echo "two6: wall $(( $(date +%s) - t0 )) s for 400 games"; same two6_30001 ref_30001; same two6_30002 ref_30002
mark three6; t0=$(date +%s); play three6 30001 $(part 0 3) $((N/3)) & a=$!; play three6 30002 $(part 1 3) $((N/3)) & b=$!; play three6 30003 $(part 2 3) $((N/3)) & c=$!; wait $a $b $c
echo "three6: wall $(( $(date +%s) - t0 )) s for 600 games"; same three6_30001 ref_30001; same three6_30002 ref_30002
runs/gpuw_server.sh status f94; mark stop; runs/gpuw_server.sh stop f94; echo "stop exit $?"; runs/gpuw_server.sh status f94; echo "status after stop exit $?"
mark end; sleep 3; kill $sm $mm
cat /dev/shm/g2048-gpuw/f94.log
awk '/^---/{if(n) printf "%s: card max %d MiB, use mean %.0f%%\n", k, mx, u/n; k=$2; n=0; mx=0; u=0; next} {m=$1+0; if(m>mx) mx=m; g=$2; gsub(/[ %]/,"",g); u+=g+0; n++}' FS=, $O/smi.txt
awk '/^---/{if(k) printf "%s: client anon max %d MiB, file max %d MiB; server max %d MiB\n", k, an/1024, fi/1024, sv; k=$2; an=0; fi=0; sv=0; next}
  /^server/{if($6+0>sv) sv=$6+0; next} {for(i=1;i<=NF;i+=3){ if($(i+1)=="RssAnon:" && $(i+2)>an) an=$(i+2); if($(i+1)=="RssFile:" && $(i+2)>fi) fi=$(i+2)}}
  END{printf "%s: client anon max %d MiB, file max %d MiB; server max %d MiB\n", k, an/1024, fi/1024, sv}' $O/mem.txt
