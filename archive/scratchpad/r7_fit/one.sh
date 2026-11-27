#!/bin/bash
# one.sh NAME key=value...: one envfit run on the large file, the network goes to nets/tmp_r7_NAME.bin, then
# 262144 paired 1-ply games of the network against the f94 games of A_f94_s7.out (seed 7).
# NAME starting with x: no network is written and no games are played.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
D=${R7_DATA:-/mnt/steamlibrary/g2048math/tb/tmp_envit16i_after.bin}
name=$1; shift
net=/mnt/steamlibrary/g2048math/nets/tmp_r7_$name.bin
case $name in x*) net=-;; esac
echo "#### $name $* | $(date +%T)"
target/release/envfit $D /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin $net "$@" > $S/r7_fit/fit_$name.txt 2>&1
grep -A12 "^pass" $S/r7_fit/fit_$name.txt | cut -c1-200
if [ $net != - ]; then
  target/release/p1play $net prob $S/c9_16.bin 262144 7 $S/r7_fit/B_$name.out > $S/r7_fit/play_$name.txt 2>&1
  target/release/p1play pair $S/r7_fit/A_f94_s7.out $S/r7_fit/B_$name.out >> $S/r7_fit/play_$name.txt 2>&1
  cat $S/r7_fit/play_$name.txt | cut -c1-400
fi
echo "#### $name done | $(date +%T)"
