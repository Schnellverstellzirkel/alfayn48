#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
run() { tag=$1; n=$2; s=$3; shift 3; t0=$(date +%s); r=$(target/release/rails $n $s "$@" 2>/dev/null | grep -E "reach  2048|reach  4096|reach  8192|reach 16384|reach 32768|mean length" | tr -s ' ' | tr '\n' ' '); echo "[$tag: $n $s] $r $(( $(date +%s) - t0 )) s" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/hybrid.out; }
G="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/g_big.bin.r1 --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout eval/tdlines_layout_big.txt"
run "learned L5P5 under 16384 (six tiles 1e-2), hand-set from it with six tiles 1e-3" 500 77 $G --lhand 14 --ahead 6 --pcut 1e-2 --lhahead 6 --lhpcut 1e-3
python3 runs/rails_joint.py play /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/joint.txt --configs 150 --games 300 --seed 8100 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/joint.log 2>&1
