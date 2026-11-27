#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_v15; T=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp; G=3; bad=0
same() { if cmp -s $T/$1 $T/$2 && [ -s $T/$1 ]; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
A="--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/g_big_r1.bin --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout eval/tdlines_layout_big.txt"
run() { th=$1; out=$2; shift 2; RAYON_NUM_THREADS=$th $R "$@" 2> /dev/null > $T/big_$out; }
run 2 c $G 9 $A --ahead 3 --no4 2; run 1 e $G 9 $A --ahead 3 --no4 2; same big_c big_e "3 1 and 2 threads: --ahead 3 --no4 2"
run 1 g $G 9 $A --ahead 5 --pcut 1e-2; run 2 h $G 9 $A --ahead 5 --pcut 1e-2; same big_g big_h "3 1 and 2 threads: --ahead 5 --pcut 1e-2"
run 2 i $G 9 $A --ahead 3 --no4 2 --lhand 16; same big_c big_i "3 --lhand 16 = no --lhand: --ahead 3 --no4 2"
run 1 j $G 9 $A --ahead 5 --pcut 1e-2 --lhand 13; run 2 k $G 9 $A --ahead 5 --pcut 1e-2 --lhand 13; same big_j big_k "3 1 and 2 threads: --ahead 5 --pcut 1e-2 --lhand 13"
grep -a "mean length\|reach  8192\|reach 16384" $T/big_c | tr '\n' ' ' | cut -c1-200; echo
