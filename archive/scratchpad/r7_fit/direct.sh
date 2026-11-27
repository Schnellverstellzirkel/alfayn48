#!/bin/bash
# direct.sh NAME key=value...: a short run on cores 10,11 (under 2 GB, under a minute), network kept only if KEEP=1, 65536 paired games
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_LOADFROM=32256
D=${R7_DATA:-/mnt/steamlibrary/g2048math/tb/tmp_envit16i_after.bin}
name=$1; shift; net=/mnt/steamlibrary/g2048math/nets/tmp_r7_$name.bin
taskset -c 10,11 target/release/envfit $D /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin $net nhold=2e6 "$@" > $S/r7_fit/fit_$name.txt 2>&1
grep -A12 "^pass" $S/r7_fit/fit_$name.txt | tail -1 | cut -c1-200
taskset -c 10,11 target/release/p1play $net prob $S/c9_16.bin 65536 7 $S/r7_fit/B_$name.out > $S/r7_fit/play_$name.txt 2>&1
target/release/p1play pair $S/r7_fit/A_f94_s7_64k.out $S/r7_fit/B_$name.out >> $S/r7_fit/play_$name.txt 2>&1
tail -1 $S/r7_fit/play_$name.txt
[ "$KEEP" = 1 ] || rm $net
