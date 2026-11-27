#!/bin/bash
# lab5a.sh (architecture agent, 2026-11-24): the chain store on Lean's G=5 lab, part A (inside the union's early window):
# G=4 W over exact G=3 (sq/prune3.sh), then the three-stage cut 0.9999: minitail_cs writes the cut, builds the stores and checks
# the store leaf on all 195.3M states (MINI_CSOUT), then the 2-ply player value with every leaf from the f32 and u12 stores.
# Lean's value at this cut: 0.998636 (sq/prune3.txt). g4w.bin stays for part B.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; CS=$S/cs; MT=$S/tgt_cslab/release/minitail_cs; cd $CS
P4=""; P5=""; for c in 7 6 5 4; do P4="$P4 0:8,1:7,2:6,3:5,$c:4"; P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
T() { /usr/bin/time -f "  [%e s, %M KB]" "$@"; }
echo "start $(date +%H:%M)"
MINI_GOALCELL=7 MINI_PLAY=0 MINI_SELF=1 MINI_SHIFTREF=$CS/g3.bin MINI_SELFDUMP=$CS/g4w.bin T $MT 4 4 1 $P4 2>&1 | grep "^self\|\[\|panic"
f=0.9999; echo "== cut $f $(date +%H:%M)"
MINI_GOALCELL=7 MINI_PLAY=0 MINI_PLY=2 MINI_GAPFB=prune MINI_MASS=$f MINI_MASS4=$f MINI_MASS3=$f MINI_SHIFTREF=$CS/g4w.bin MINI_REF2=$CS/g3.bin MINI_CSOUT=$CS/lab5_$f T $MT 4 5 1 $P5 2>&1 | grep "^prune\|^bags\|^csout\|differs\|\[\|panic"
for c in f32 u12; do echo "$c $(date +%H:%M)"; MINI_GOALCELL=7 MINI_PLAY=0 MINI_PLY=2 MINI_SHIFTREF=$CS/g4w.bin MINI_CSREAD=$CS/lab5_${f}_$c.cs T $MT 4 5 1 $P5 2>&1 | grep "play9\|\[\|panic" | sed "s/^/$c: /"; done
rm -f $CS/lab5_${f}_L?.bin $CS/lab5_${f}_bag_L?.bin; echo "end $(date +%H:%M)"
