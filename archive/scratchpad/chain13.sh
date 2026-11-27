#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
run() { tag=$1; n=$2; s=$3; shift 3; t0=$(date +%s); r=$(target/release/rails $n $s "$@" 2>/dev/null | grep -E "reach  2048|reach  4096|reach  8192|reach 16384|reach 32768|mean length" | tr -s ' ' | tr '\n' ' '); echo "[$tag: $n $s] $r $(( $(date +%s) - t0 )) s" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/hybrid.out; }
A="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/all5_s4_r2.bin --lshapes lines,squares,L,T,S --lstages 11,12,13"
E="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/e5.bin.r2 --lshapes lines,squares,L,T,S --lstages 11,12,13"
run "learned r2 under 8192, hand-set from it, six tiles cutoff 1e-2" 1000 2300 $A --lhand 13 --ahead 6 --pcut 1e-2
run "learned E r2 under 8192, hand-set from it, six tiles cutoff 1e-2" 1000 2300 $E --lhand 13 --ahead 6 --pcut 1e-2
python3 runs/rails_joint.py play /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/joint.txt --configs 150 --games 300 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/joint.log 2>&1
