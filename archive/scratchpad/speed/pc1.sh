#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_pcut1; T=$(mktemp -d -p /tmp/claude-1000)
same() { cmp -s $T/$1 $T/$2 && echo "same   $3" || echo "DIFF   $3"; }
for A in "--v 30 --ahead 3 --no4 2" "--v 30 --ahead 3" "--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/real1x4.ltab --lstages 11,12,13 --ahead 3 --no4 2" "--v 31 --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/lsL.ltab --lshapes lines,squares,L --ahead 2"; do
  $R 6 9 $A > $T/a.out 2>/dev/null; $R 6 9 $A --pcut 1e-300 > $T/b.out 2>/dev/null; same a.out b.out "P = 1e-300 against no --pcut: $(echo $A | cut -c1-60)"; done
A="--v 30 --ahead 5 --pcut 1e-3"
RAYON_NUM_THREADS=1 $R 4 9 $A > $T/c1.out 2> $T/c1.err; RAYON_NUM_THREADS=2 $R 4 9 $A > $T/c2.out 2>/dev/null; G2048_PCUT_NOTABLE=1 $R 4 9 $A > $T/c3.out 2>/dev/null
same c1.out c2.out "P = 1e-3 at 5 tiles: 1 thread and 2 threads"; same c1.out c3.out "P = 1e-3 at 5 tiles: with and without the table"
grep -a pcut $T/c1.err | cut -c1-200; grep -a "mean length" $T/c1.out | cut -c1-80; rm -rf $T
