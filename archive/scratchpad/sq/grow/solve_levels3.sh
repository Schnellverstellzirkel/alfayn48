#!/bin/bash
# solve_levels3.sh R L [EXTRA ARGS]: solve level L on the list in R (with --bagmm), then write R/L$L.done
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; R=$1; L=$2; shift 2; B=/mnt/steamlibrary/g2048math/tgt_lean/release/blkud
echo "== scale $L $*"; /usr/bin/time -v $B $((8-L)) $R/arr_union_L$L.bin --arrin $R/arr_union_L$L.bin --smin $((32512>>L)) --scap $(((32848>>L)+64)) --target $((15-L)) --dup $((10-L)) --u16 --keepout $S/keep9999_L$L.bin $R/keep9999v_L$L.bin --bagout $R/bag_L$L.bin --bagmm $R/bagmm_L$L.bin "$@" 2>&1 | grep -E "^G = |^keep|^bag|solved in|Elapsed|Maximum resident|rror|panic"
[ -s $R/bag_L$L.bin ] && echo "L$L $(date +%H:%M)" > $R/L$L.done
