#!/bin/bash
# data agent: the envelope table read on demand (G2048_ENVLAZY=1, src/repr_env.rs). (1) resident memory of a player job,
# old reader against on-demand reader, 2 games at 3-ply on the CPU; (2) 500-game byte check of THE flight player with
# the on-demand reader against p4s_30001 (luck_v22p), with memory samples every 10 s.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_BIN=$S/env2/luck_envlz
ENV=/mnt/steamlibrary/g2048math/tb/keep_env30656.pol
sample() { # $1 = pid of player.sh, $2 = output, $3 = period
  local c=""; while kill -0 $1 2>/dev/null; do [ -z "$c" ] && c=$(cat /proc/$1/task/*/children 2>/dev/null | awk '{print $1}')
    if [ -n "$c" ] && [ -r /proc/$c/smaps ]; then
      awk -v t=$(date +%s) -v e=$ENV '/^[0-9a-f]+-[0-9a-f]+ /{n=$6} /^Rss:/{r+=$2; if(n==e) er+=$2; if(n=="") an+=$2} /^Pss:/{p+=$2} END{if(r>0) printf "%d rss_MB %.0f pss_MB %.0f anon_MB %.0f env_rss_MB %.1f\n", t, r/1024, p/1024, an/1024, er/1024}' /proc/$c/smaps >> $2 2>/dev/null; fi
    sleep $3; done; }
for m in old lazy; do
  [ $m = lazy ] && export G2048_ENVLAZY=1 || unset G2048_ENVLAZY
  PLAYER_DROP=rule bash runs/player.sh 2 5 $S/env2/c_$m.out $S/pool_start.bin > $S/env2/c_$m.txt 2>&1 & p=$!
  sample $p $S/env2/c_$m.mem 1; wait $p; grep envpol $S/env2/c_$m.log | head -1 | cut -c1-160
  echo "$m: peak $(sort -k3 -n $S/env2/c_$m.mem | tail -1)"
done
cmp $S/env2/c_old.out $S/env2/c_lazy.out && echo "CPU 2 games: same bytes"
export G2048_ENVLAZY=1
/usr/bin/time -f "flight lazy user %U sys %S wall %e" bash runs/player.sh 500 30001 $S/env2/f_lazy_30001.out $S/pool_start.bin > $S/env2/f.txt 2>&1 & p=$!
sample $p $S/env2/f.mem 10; wait $p; tail -3 $S/env2/f.txt
grep envpol $S/env2/f_lazy_30001.log | cut -c1-200
echo "flight peak $(sort -k3 -n $S/env2/f.mem | tail -1); last $(tail -1 $S/env2/f.mem)"
cmp $S/p4s_30001.out $S/env2/f_lazy_30001.out && echo "FLIGHT 500: SAME BYTES as luck_v22p p4s_30001"
md5sum $S/p4s_30001.out $S/env2/f_lazy_30001.out
