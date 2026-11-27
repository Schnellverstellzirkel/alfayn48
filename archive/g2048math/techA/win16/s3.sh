#!/bin/bash
# s3.sh (tech A 2026-11-26): depth-3 exact survival of every move on the window boards with at most 1 empty cell of the 400 games.
W=/mnt/steamlibrary/g2048math/techA/win16; S=/mnt/steamlibrary/g2048math/techA/target/release/survd
$S 3 $W/full_L.txt > $W/full_L.s3 & $S 3 $W/full_W.txt > $W/full_W.s3 & wait; echo done
