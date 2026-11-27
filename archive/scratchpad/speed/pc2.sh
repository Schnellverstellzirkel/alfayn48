#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048; R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_pcut1; T=$(mktemp -d -p /tmp/claude-1000)
same() { cmp -s $T/$1 $T/$2 && echo "same   $3" || echo "DIFF   $3"; }
A="--v 30 --ahead 4 --pcut 1e-2"
RAYON_NUM_THREADS=1 $R 2 9 $A > $T/c1.out 2> $T/c1.err; RAYON_NUM_THREADS=2 $R 2 9 $A > $T/c2.out 2>/dev/null; G2048_PCUT_NOTABLE=1 RAYON_NUM_THREADS=2 $R 2 9 $A > $T/c3.out 2>/dev/null
same c1.out c2.out "P = 1e-2 at 4 tiles: 1 thread and 2 threads"; same c1.out c3.out "P = 1e-2 at 4 tiles: with and without the table"
grep -a pcut $T/c1.err | cut -c1-200; grep -a "mean length" $T/c1.out | cut -c1-80; rm -rf $T
