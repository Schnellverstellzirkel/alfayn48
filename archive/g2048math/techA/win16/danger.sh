#!/bin/bash
# danger.sh (tech A 2026-11-26): depth-6 survival and the table masks on the full boards with at most 2 legal moves of the window,
# 200 lost and 200 won games.
W=/mnt/steamlibrary/g2048math/techA/win16; T=/mnt/steamlibrary/g2048math/techA/target/release; M=/mnt/steamlibrary/g2048math/blk
$T/survd 6 $W/danger_L.txt > $W/danger_L.s6 & $T/survd 6 $W/danger_W.txt > $W/danger_W.s6 & wait
$T/umadv $M/sq8y,$M/uni8q,$M/st11k,$M/uni6x,$M/st13c,$M/st12i $W/danger_L.txt > $W/danger_L.adv & $T/umadv $M/sq8y,$M/uni8q,$M/st11k,$M/uni6x,$M/st13c,$M/st12i $W/danger_W.txt > $W/danger_W.adv & wait; echo done
