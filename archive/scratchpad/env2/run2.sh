#!/bin/bash
# data agent: block dictionaries on first use (G2048_DDLAZY=1, src/repr_zread.rs) with the envelope on demand.
# (0) open cost of all block layers with and without; (1) CPU 2 games, memory with and without; (2) 500 flight games
# against p4s_30001 with memory samples every 10 s.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_BIN=$S/env2/luck_dd G2048_ENVLAZY=1
ulimit -n 262144
T="$M/blkz/st13c $M/blkz/st12i $M/blkz/st11k $M/blkz/st11j $M/blkz/uni6x $M/blkz/uni8q"
echo "open, eager: $($S/env2/repr_openmem $T)"; echo "open, lazy: $(G2048_DDLAZY=1 $S/env2/repr_openmem $T)"
sample() { # $1 = output: samples the luck process of PLAYER_BIN until it ends
  local p="" i=0; while [ -z "$p" ] && [ $i -lt 240 ]; do i=$((i+1)); for d in /proc/[0-9]*; do [ "$(readlink $d/exe 2>/dev/null)" = "$PLAYER_BIN" ] && p=${d#/proc/}; done; sleep 0.5; done
  while kill -0 $p 2>/dev/null; do awk -v t=$(date +%s) '/^[0-9a-f]+-[0-9a-f]+ /{n=$6} /^Rss:/{r+=$2; if(n=="") an+=$2; if(n ~ /shared\/j11/) nt+=$2} /^Pss:/{q+=$2} END{if(r>0) printf "%d rss_MB %.0f pss_MB %.0f anon_MB %.0f net_MB %.0f\n", t, r/1024, q/1024, an/1024, nt/1024}' /proc/$p/smaps >> $1 2>/dev/null; sleep $2; done; }
for m in 0 1; do
  sample $S/env2/d_cpu$m.mem 1 & sp=$!
  G2048_DDLAZY=$m PLAYER_DROP=rule bash runs/player.sh 2 5 $S/env2/d_cpu$m.out $S/pool_start.bin > /dev/null 2>&1; wait $sp
  echo "cpu DDLAZY=$m: last $(tail -1 $S/env2/d_cpu$m.mem)"
done
cmp $S/env2/d_cpu0.out $S/env2/d_cpu1.out && cmp $S/env2/d_cpu0.out $S/env2/c_old.out && echo "CPU 2 games: same bytes"
export G2048_DDLAZY=1
sample $S/env2/d_f.mem 10 & sp=$!
/usr/bin/time -f "flight user %U sys %S wall %e" bash runs/player.sh 500 30001 $S/env2/d_f_30001.out $S/pool_start.bin 2>&1 | tail -2; wait $sp
echo "flight peak $(sort -k3 -n $S/env2/d_f.mem | tail -1); last $(tail -1 $S/env2/d_f.mem)"
cmp $S/p4s_30001.out $S/env2/d_f_30001.out && echo "FLIGHT 500: SAME BYTES as p4s_30001"; md5sum $S/env2/d_f_30001.out
