#!/bin/bash
# u6probe.sh (Lean 2026-11-27): uni6x's exact value on the plans' home end boards: uni6x's own list and settings (G 6, target 15,
# scap 32848, dup 10, hcap 80, exits 0, u16, from 30720), --probe on lean_sq/u6_end.bin.
L=/mnt/steamlibrary/g2048math/lean_sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release; U=/mnt/steamlibrary/g2048math/blk/uni6x
/usr/bin/time -f "%e s %M KB" $T/blkud 6 $L/u6_end.bin --arrin $U/arr.bin --smin 30720 --target 15 --scap 32848 --dup 10 --hcap 80 --u16 --outv 0 --probe $L/u6_end.bin $L/u6_end.txt 2>&1 | grep -vE "^   family|tile sum [0-9]+, "
