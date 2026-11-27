#!/bin/bash
# round part B: L2, then the re-measure on real roots
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; R=$1; T=/mnt/steamlibrary/g2048math/tgt_lean/release
ROOTS=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/roots32512_plain9999.bin
bash $S/grow/solve_levels2.sh $R $T/blkud 2
while pgrep -f "grow/roundA.sh" >/dev/null; do sleep 30; done
echo "== exit census"; $T/exitarr "$R/keep9999v_L{L}.bin" "$R/bag_L{L}.bin" $R $ROOTS $R/exit 0.9 2>&1 | grep -v "^   [0-9a-f]\{16\}"
echo "== data's 2-ply read, real roots, base"; S2P_ROOTS=$ROOTS /usr/bin/time -f '%e s %M KB' /home/amipo/workspace/Glass-of-water/g2048/target/release/repr_store2ply "$R/keep9999v_L{L}.bin" "$R/bag_L{L}.bin" 2>&1
echo "== data's 2-ply read, real roots, diagnostics"; S2P_ROOTS=$ROOTS S2P_DIAG=1 S2P_DIAGONLY=1 /home/amipo/workspace/Glass-of-water/g2048/target/release/repr_store2ply "$R/keep9999v_L{L}.bin" "$R/bag_L{L}.bin" 2>&1
