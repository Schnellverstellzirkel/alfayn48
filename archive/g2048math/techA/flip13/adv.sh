#!/bin/bash
# adv.sh (tech A 2026-11-26): mask advice of the live tables and of the arm's tables (st13c -> lean_exits/st13c_ss1b64) on the
# st13c-window boards of the 212 flipped games of st13ss1_own23552_2.
F=/mnt/steamlibrary/g2048math/techA/flip13; T=/mnt/steamlibrary/g2048math/techA/target/release; M=/mnt/steamlibrary/g2048math/blk
$T/umadv $M/sq8y,$M/uni8q,$M/st11k,$M/uni6x,$M/st13c,$M/st12i $F/boards.txt > $F/old.adv &
$T/umadv $M/sq8y,$M/uni8q,$M/st11k,$M/uni6x,/mnt/steamlibrary/g2048math/lean_exits/st13c_ss1b64,$M/st12i $F/boards.txt > $F/new.adv &
wait; echo done
