#!/bin/bash
# g1hx/chk.sh (networks agent 2026-11-23 16:10, coordinator's urgent g1h check): 200 games of seed 35001 from empty, the headline's frozen confs.
# (a) pre and g1h with --dump 32512: the arrival boards at 32512 must be the same if the arms differ only from 32512.
# (b) luck_v22g with MAXLAM unset (conf_g1h minus the MAXLAM line), whole games: must give the rows of pre_35001.out (luck_v22u).
cd /home/amipo/workspace/Glass-of-water/g2048
H=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/hl; D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/g1hx
grep -v "G2048_MAXLAM" $H/conf_g1h.conf > $D/conf_off.conf
for a in pre g1h; do [ -s $D/d_$a.bin ] || env G2048_HUGE=0 PLAYER_CONF=$H/conf_$a.conf bash runs/player.sh 200 35001 $D/d_$a.out "" --dump 32512 $D/d_$a.bin > /dev/null 2>&1; echo "$a dump done $(date +%H:%M)"; done
[ -s $D/off.out ] || env G2048_HUGE=0 PLAYER_CONF=$D/conf_off.conf bash runs/player.sh 200 35001 $D/off.out > /dev/null 2>&1; echo "off done $(date +%H:%M)"
