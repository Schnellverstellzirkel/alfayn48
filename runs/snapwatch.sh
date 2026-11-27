#!/bin/bash
# Score the snapshots of a running trainer as they appear: 1-ply over 2000 games.
# Usage: snapwatch.sh NAME OUTPREFIX T1 T2 ...   (waits for weights/NAME_tT.bin, writes eval/OUTPREFIX_tT.txt)
cd /home/amipo/workspace/Glass-of-water/g2048
NAME=$1; OUT=$2; shift 2
for T in "$@"; do
  until [ -f weights/${NAME}_t$T.bin ]; do sleep 30; done
  sleep 5
  target/release/eval weights/${NAME}_t$T.bin 8x6 2000 424242 1 --out eval/${OUT}_t$T.csv > eval/${OUT}_t$T.txt 2>&1
  echo "$OUT t$T $(grep -o '32768[^|]*' eval/${OUT}_t$T.txt | head -n 1) $(date +%H:%M)" >> eval/ft.log
done
