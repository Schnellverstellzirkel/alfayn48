#!/bin/bash
# surv.sh (tech A 2026-11-26): survd depth 6 on the last 40 boards and depth 10 on the last 12 boards of the 200 lost games, 2 at a time.
W=/mnt/steamlibrary/g2048math/techA/win16; T=/mnt/steamlibrary/g2048math/techA/target/release
printf "6 p6_00\n6 p6_01\n10 p10_00\n10 p10_01\n10 p10_02\n" | xargs -P 2 -L 1 bash -c '[ -s '$W'/$1.s ] || '$T'/survd $0 '$W'/$1 > '$W'/$1.s'
cat $W/p6_00.s $W/p6_01.s > $W/tail_L.s6; cat $W/p10_00.s $W/p10_01.s $W/p10_02.s > $W/tail12_L.s10; echo done
