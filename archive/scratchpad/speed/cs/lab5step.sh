#!/bin/bash
# lab5step.sh STEP [CUT] (architecture agent, 2026-11-24): one step of the chain store test on Lean's G=5 lab (sq/prune3.sh's cut), so each
# job declares only what its step needs. check: build the lab copy, the G=4 windowed play must give 0.998743659 (minitail's value).
# self: G=4 W over exact G=3. out CUT: write the cut, build the stores, leaf check on all 195.3M states. play CUT CODES: 2-ply value per store.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; CS=$S/cs; MT=$S/tgt_cslab/release/minitail_cs; cd $CS
P4=""; P5=""; for c in 7 6 5 4; do P4="$P4 0:8,1:7,2:6,3:5,$c:4"; P5="$P5 0:9,1:8,2:7,3:6,$c:5"; done
T() { /usr/bin/time -f "  [%e s, %M KB]" "$@"; }
echo "$1 $2 start $(date +%H:%M)"
case $1 in
  check) MINI_GOALCELL=7 MINI_PLAY=0 MINI_PLY=2 MINI_SHIFTREF=$CS/g3.bin MINI_CSREAD=$CS/lab4_f32.cs T $MT 4 4 1 $P4 2>&1 | grep "play9\|\[\|panic" ;;
  self) MINI_GOALCELL=7 MINI_PLAY=0 MINI_SELF=1 MINI_SHIFTREF=$CS/g3.bin MINI_SELFDUMP=$CS/g4w.bin T $MT 4 4 1 $P4 2>&1 | grep "^self\|\[\|panic" ;;
  out) f=$2; MINI_GOALCELL=7 MINI_PLAY=0 MINI_PLY=2 MINI_GAPFB=prune MINI_MASS=$f MINI_MASS4=$f MINI_MASS3=$f MINI_SHIFTREF=$CS/g4w.bin MINI_REF2=$CS/g3.bin MINI_CSOUT=$CS/lab5_$f T $MT 4 5 1 $P5 2>&1 | grep "^prune\|^bags\|^csout\|differs\|\[\|panic"
       rm -f $CS/lab5_${f}_L?.bin $CS/lab5_${f}_bag_L?.bin ;;
  play) f=$2; for c in $3; do echo "$c $(date +%H:%M)"; MINI_GOALCELL=7 MINI_PLAY=0 MINI_PLY=2 MINI_SHIFTREF=$CS/g4w.bin MINI_CSREAD=$CS/lab5_${f}_$c.cs T $MT 4 5 1 $P5 2>&1 | grep "play9\|\[\|panic" | sed "s/^/$c: /"; done ;;
esac
echo "$1 $2 end $(date +%H:%M)"
