#!/bin/bash
# data agent: byte check of G2048_NETOVL (net.rs hook in the tree copy, binary luck_ovl). Each pair plays the same
# games with the full derived file and with f94 + its overlay; the .out files must be the same bytes.
# (1) CPU with the depth rule and --fold (PLAYER_FLIGHT=0): blk1, 100 games of leaf_f94_16384 to +2048 (--pstop).
# (2) flight: blk1 and stg, 100 games of leaf_f94_16384 to the end. (3) control: luck_ovl without the overlay
# against luck_v22f, f94, the same 100 flight games. Shared copies go to the scratchpad (not /mnt), deleted after.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; O=$S/ovl
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_BIN=$O/luck_ovl G2048_NETSHARE_DIR=$O/share
P=$M/pools/leaf_f94_16384.bin
samp() { # $1 = output, $2 = pid of the arm: stops as soon as the arm has ended (a player that never starts)
  local p="" i=0; while [ -z "$p" ] && [ $i -lt 600 ] && kill -0 $2 2>/dev/null; do i=$((i+1)); for d in /proc/[0-9]*; do [ "$(readlink $d/exe 2>/dev/null)" = "$PLAYER_BIN" ] && p=${d#/proc/}; done; sleep 0.5; done
  [ -z "$p" ] && return; while kill -0 $p 2>/dev/null; do awk -v t=$(date +%s) '/^[0-9a-f]+-[0-9a-f]+ /{n=$6} /^Rss:/{r+=$2; if(n=="") an+=$2; if(n ~ /share\//) nt+=$2} /^Private_Dirty:/{if(n ~ /share\//) pd+=$2} END{if(r>0) printf "%d rss_MB %.0f anon_MB %.0f net_MB %.0f net_private_MB %.0f\n", t, r/1024, an/1024, nt/1024, pd/1024}' /proc/$p/smaps >> $1 2>/dev/null; sleep 5; done; }
arm() { # name, net or overlay, mode (cpu|flight), extra
  local n=$1 w=$2 m=$3; shift 3; rm -f $O/b_$n.mem; local t0=$(date +%s)
  (   if [ "${w%.ovl}" != "$w" ]; then env G2048_NETOVL=$w $( [ $m = cpu ] && echo PLAYER_FLIGHT=0 ) bash runs/player.sh 100 41 $O/b_$n.out $P "$@" | tail -1
  else env PLAYER_NET=$w $( [ $m = cpu ] && echo PLAYER_FLIGHT=0 ) bash runs/player.sh 100 41 $O/b_$n.out $P "$@" | tail -1; fi ) & local ap=$!
  samp $O/b_$n.mem $ap; wait $ap; echo "$n: $(( $(date +%s) - t0 )) s, peak $(sort -k3 -n $O/b_$n.mem 2>/dev/null | tail -1 | cut -d' ' -f2-)"; grep -h "G2048_NETOVL\|shared network:" $O/b_$n.log | sort | uniq -c | cut -c1-220
}
same() { cmp -s $O/b_$1.out $O/b_$2.out && echo "$1 against $2: SAME BYTES ($(md5sum < $O/b_$1.out | cut -c1-12))" || echo "$1 against $2: DIFFERENT"; }
mkdir -p $O/share
arm cpu_full $M/nets/blk1_f94.bin cpu --pstop 2048; arm cpu_ovl $M/ovl/blk1_f94.ovl cpu --pstop 2048; same cpu_full cpu_ovl
du -sh $O/share; rm -f $O/share/*
arm fl_full $M/nets/blk1_f94.bin flight; arm fl_ovl $M/ovl/blk1_f94.ovl flight; same fl_full fl_ovl
rm -f $O/share/*
arm st_full $M/nets/stg_f94.bin flight; arm st_ovl $M/ovl/stg_f94.ovl flight; same st_full st_ovl
rm -f $O/share/*
unset G2048_NETSHARE_DIR
arm ctl_hook $M/nets/j11_ema_f94.bin flight; PLAYER_BIN=$M/bin/luck_v22f arm ctl_v22f $M/nets/j11_ema_f94.bin flight; same ctl_hook ctl_v22f
