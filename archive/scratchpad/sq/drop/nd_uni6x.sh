#!/bin/bash
# uni6x_nd2: the new code only where live uni6x advises and the sums1 set is narrower or disjoint; check; set changes against live
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release; M=/mnt/steamlibrary/g2048math/blk
export RAYON_NUM_THREADS=2
$T/dropstat merge $M/uni6x $S/lean_exits/uni6x_ss1b64 $S/lean_exits/uni6x_nd2 --advised
du -sh $S/lean_exits/uni6x_nd2
$T/dropstat mcheck $M/uni6x $S/lean_exits/uni6x_ss1b64 $S/lean_exits/uni6x_nd2 --advised
echo "== the 72 boards"; $T/exitvis advise $M/uni6x $S/lean_exits/uni6x_ss1b64 $S/lean_exits/uni6x_nd2 -- $(cat $S/census/ev72.hex) | awk -F'|' '{split($3,a,":"); split($4,b,":"); if (a[2]!=b[2]) n++} END {print NR, "boards;", n+0, "where nd2 differs from the full mask"}'
echo "== set changes of nd2 against live (games from empty)"; $T/exitvis cmpmask $M/uni6x $S/lean_exits/uni6x_nd2 $S/census/exitadj_uni6x.bin 12000 $S/census/disjoint_uni6x_nd2.bin $S/census/admit_uni6x_nd2.bin
echo "nd_uni6x done $(date +%H:%M)"
