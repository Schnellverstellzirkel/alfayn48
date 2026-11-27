#!/bin/bash
# t20.sh LOG THREADS ROUNDS BINARY..: rails on the twenty-stage table at six tiles with 1e-2, from the 16384 pool (16 games) and from an empty board (8 games): CPU s and md5 of the output
cd /home/amipo/workspace/Glass-of-water/g2048; L=$1; export RAYON_NUM_THREADS=$2; R=$3; shift 3; T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp
A="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/e20_r6_f.bin --lshapes lines,squares,L,T,S --lstages 11,12,13,14 --lsums 10240,12288,14336,15360,20480,24576,26624,28672,29696,30720,31232,31744,32256,32512,32768 --llayout /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/layout_e20.txt --ahead 6 --pcut 1e-2 --stopat 15"
one() { tag=$1; b=$2; shift 2; perf stat -e task-clock -x, -o $T/t20.$$.perf $b "$@" $A > $T/t20.$$.out 2> /dev/null; echo "$tag $(basename $b): $(awk -F, '/task-clock/{printf "%.1f CPU s", $1 / 1000}' $T/t20.$$.perf) | $(md5sum < $T/t20.$$.out | cut -c1-12) | $(grep -o "reach 32768: *[0-9.]*%" $T/t20.$$.out)" >> $L; }
: > $L
for r in $(seq $R); do for b in "$@"; do one pool $b 16 9 --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/dump_v30_a4_min13.bin --poolmin 14 --poolmax 14; done; done
for r in $(seq $R); do for b in "$@"; do one empty $b 8 9; done; done
