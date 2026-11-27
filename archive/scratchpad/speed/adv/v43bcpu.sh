#!/bin/bash
# v43bcpu.sh F (architecture agent 2026-11-27 13:15, coordinator 13:09): chunk F of the v43b seed-1 proof on the CPU path (PLAYER_FLIGHT=0, the
# certified rescue: chk41, bl5chk, chk5 equal), for a chunk that cannot get room on the card; cmp with its slice of the seed-1 control.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; R=$A/v43bseed
B=$M/traces/base/c_5ba50e4da816_empty_4000_1.out; f=$1
cd /home/amipo/workspace/Glass-of-water/g2048; for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do [ "$v" = G2048_QJOB ] || unset $v; done
t1=$(date +%s); rm -f $R/t_c$f.cpu.out
PLAYER_FLIGHT=0 PLAYER_CONF=runs/player_stack5.conf bash runs/player.sh 250 1 $R/t_c$f.cpu.out "" --first $f > $R/t_c$f.cpu.run 2>&1
n=$(wc -l < $R/t_c$f.cpu.out 2>/dev/null || echo 0)
if [ "$n" = 250 ] && sed -n "$((f + 1)),$((f + 250))p" $B | cmp -s - $R/t_c$f.cpu.out; then r=EQUAL; mv $R/t_c$f.cpu.out $R/t_c$f.out; elif [ "$n" != 250 ]; then r="FAILED ($n games)"; else r="NOT EQUAL"; fi
echo "v43bseed: chunk $f (CPU path): $r, $(( $(date +%s) - t1 )) s ($(date +%H:%M))"
