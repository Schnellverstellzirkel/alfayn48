#!/bin/bash
# cas5play.sh (Lean 2026-11-27): as each plan's P4 0.1 solve (cas5.sh) lands, play its mask from its 938 entries (8 plays each, P4 0.1,
# seed 1127; dropstat maskplay, end boards checked against uni6x's list), then delete the mask (3.5 GB each on /). Output lean_sq/cas5play.out.
L=/mnt/steamlibrary/g2048math/lean_sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release; MK=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/casmask
cd /home/amipo/workspace/Glass-of-water/g2048
for V in a b c d; do
  until grep -q "cas5_${V}_p0.1" $L/cas5.out 2>/dev/null; do grep -qE "rror|panic" $L/cas5.out 2>/dev/null && exit 1; sleep 30; done
  bash runs/qrun.sh math 1 3 --est 120 --value 66 -- $T/dropstat maskplay $MK/w$V $L/cas_w${V}_ent.bin 8 1127 0.1 $L/cas5m_$V.txt /mnt/steamlibrary/g2048math/blk/uni6x 2>&1 | tail -1 >> $L/cas5play.out
  rm -rf $MK/w$V; done
rm -rf $MK/wref
