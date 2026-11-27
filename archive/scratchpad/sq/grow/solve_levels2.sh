#!/bin/bash
# solve_levels.sh R BIN L...: solve the listed levels on the lists in R
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; R=$1; B=$2; shift 2
for L in $*; do echo "== scale $L ($B)"; /usr/bin/time -v $B $((8-L)) $R/arr_union_L$L.bin --arrin $R/arr_union_L$L.bin --smin $((32512>>L)) --scap $(((32848>>L)+64)) --target $((15-L)) --dup $((10-L)) --u16 --keepout $S/keep9999_L$L.bin $R/keep9999v_L$L.bin --bagout $R/bag_L$L.bin --bagmm $R/bagmm_L$L.bin 2>&1 | grep -E "^--arrin|^G = |^keep|^bag|solved in|Elapsed|Maximum resident|rror|panic"; done
