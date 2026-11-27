#!/bin/bash
# lines16.sh (tech A 2026-11-26): exact move values over the last 16 moves before the 32512 arrival, lowest 200 and top 200 games,
# leaves = solve A (in-frame values at 32512; missing leaves counted 0 and dumped for a probe). Two games: PRUNE=1 (any arrangement,
# the wall 16384 8192 4096 kept) and PRUNE=2 (uni8q's frame: 956 arrangements, content cap 160).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=/mnt/steamlibrary/g2048math/techA/arr32k
export LEAFS=32512 LEAFV=$S/cut32512_eps9999_A.bin,$S/cut32512_epsfringe_A.bin,$S/cut32512_plain9999_A.bin RAYON_NUM_THREADS=2 FRAMEARR=/mnt/steamlibrary/g2048math/blkz/uni8q/arr.bin
E=/mnt/steamlibrary/g2048math/techA/target/release/endsolve
PRUNE=2 LEAFDUMP=$D/lt16_f.miss $E lines $D/lt_d16.txt 3e8 0 > $D/lt16_f.out 2>&1
PRUNE=1 LEAFDUMP=$D/lt16_a.miss $E lines $D/lt_d16.txt 3e8 0 > $D/lt16_a.out 2>&1
