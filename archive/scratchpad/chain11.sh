#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
T="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/td/all5_s4_r2.bin --lshapes lines,squares,L,T,S --lstages 11,12,13"
run() { n=$1; s=$2; shift 2; t0=$(date +%s); r=$(target/release/rails $n $s $T "$@" 2>/dev/null | grep -E "reach  2048|reach  4096|reach  8192|reach 16384|reach 32768|mean length" | tr -s ' ' | tr '\n' ' '); echo "[five shapes r2: $n $s $*] $r $(( $(date +%s) - t0 )) s" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pcut.out; }
run 500 2200 --ahead 6 --pcut 1e-2
run 500 2201 --ahead 8 --pcut 1e-2
