#!/bin/bash
# livepair2.sh UNTIL_EPOCH (livepair.sh, ub only, seeds 33009 to 33016: ul is settled at +0.06 +- 0.32)
# livepair.sh UNTIL_EPOCH (architecture agent, 2026-11-22 05:45; coordinator: the arm that goes into player.conf needs its own pair on the
# live conf): UMPLY on the live player (N/player_live4.conf = runs/player.conf of 05:40, luck_v22n), binary luck_v22n_up (live src + the
# UMPLY port) for every arm. First the base on 500 games of pool_start seed 30001 against the live byte check (md5 ea6ac1f3de2d), then
# from empty (500 games a seed, seeds 33001 on): base, ul (K=2 below 28672), ub (K=2 below 32768)
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; END=$1
P0=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pool_start.bin
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live4.conf PLAYER_BIN=$N/luck_v22n_up
exec 9> $N/livepair.lock; flock -n 9 || { echo "another slot holds the lock"; exit 0; }
left() { echo $(( END - $(date +%s) )); }
if [ ! -s $N/lp_check.out ]; then bash runs/player.sh 500 30001 $N/lp_check.out $P0 > /dev/null 2>&1
  m=$(md5sum < $N/lp_check.out | cut -c1-12); [ "$m" = ea6ac1f3de2d ] && echo "check: base of luck_v22n_up = the live player's bytes ($m)" || { echo "check: md5 $m, not ea6ac1f3de2d: no pairs"; rm -f $N/lp_check.out; exit 1; }; fi
# the arm must fire (networks agent 05:55): ul on the first 20 games must differ from the base's first 20, with its --umask changed counts
if [ ! -s $N/lp_fire.out ]; then G2048_UMPLY=2 G2048_UMPLYB=0:28672 bash runs/player.sh 20 30001 $N/lp_fire.out $P0 > /dev/null 2>&1
  head -20 $N/lp_check.out | cmp -s - $N/lp_fire.out && { echo "fire check: ul plays the same 20 games as base: no pairs"; rm -f $N/lp_fire.out; exit 1; } || echo "fire check: ul changes play ($(paste -d' ' <(head -20 $N/lp_check.out | awk '{print $NF}') <(awk '{print $NF}' $N/lp_fire.out) | awk '$1!=$2' | wc -l) of 20 games end differently)"
  grep -h "umask [0-9]:" $N/lp_check.log | head -3 | cut -c1-80; grep -h "umask [0-9]:" $N/lp_fire.log | head -3 | cut -c1-80; fi
run() { local out=$1 seed=$2 arm=$3; [ -s $out ] && return 0; [ $(left) -lt 800 ] && return 1
  unset G2048_UMPLY G2048_UMPLYB
  case $arm in ul) export G2048_UMPLY=2 G2048_UMPLYB=0:28672;; ub) export G2048_UMPLY=2 G2048_UMPLYB=0:32768;; esac
  local t0=$(date +%s)
  timeout $(( $(left) - 5 )) bash runs/player.sh 500 $seed $out.part $P0 > /dev/null 2>&1 && [ $(wc -l < $out.part) -eq 500 ] \
    && { mv $out.part $out; echo "$(basename $out): $(( $(date +%s) - t0 )) s ($(date +%H:%M))"; return 0; }
  rm -f $out.part; echo "$(basename $out): stopped at $(date +%H:%M)"; return 1; }
go() { for k in $(seq 9 16); do for arm in base ub; do run $N/lpe_${arm}_$((33000 + k)).out $((33000 + k)) $arm || return; done; done; }
go
for arm in ul ub; do a=""; b=""; for f in $N/lpe_${arm}_*.out; do [ -e "$f" ] || continue; s=${f##*_}; [ -s $N/lpe_base_$s ] && { a="$a $N/lpe_base_$s"; b="$b $f"; }; done
  [ -n "$a" ] && { echo "== live conf, base against $arm"; python3 runs/luckfit.py $a --pair $b --both 2>&1 | tail -1; python3 $N/stageout.py lpe $arm; }; done
