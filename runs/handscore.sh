#!/bin/bash
# runs/handscore.sh NAME [UNTIL_FOLDS]: hand scores of a joint run while the watcher is short of memory (2026-11-14).
# After each save of the moving average (nets/NAME_ema.bin, fold count in .n) it plays the 3,686 arrival boards at
# 31744 at 3-ply on 3 niced threads and appends one line to eval/rung.txt (tag NAME_f<folds>_31744_p3).
# It waits for 7 GB of available memory, works on a copy and deletes the copy. Stops when the trainer is gone.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
M=/mnt/steamlibrary/g2048math; N=$1; MAXF=${2:-100000}; last=0
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
while :; do
  n=$(cat $M/nets/${N}_ema.bin.n 2>/dev/null || echo 0)
  if [ "$n" -gt "$last" ] && [ $(( $(date +%s) - $(stat -c %Y $M/nets/${N}_ema.bin) )) -ge 20 ]; then
    until [ "$(awk '/MemAvailable/ {print int($2/1048576)}' /proc/meminfo)" -ge 7 ]; do sleep 30; done
    cp $M/nets/${N}_ema.bin $M/nets/tmp_${N}_score.bin
    RAYON_NUM_THREADS=3 nice -n 10 bash runs/rungdepth.sh $M/nets/tmp_${N}_score.bin $M/pools/f94_3ply_31744.bin ${N}_f${n}_31744_p3 3 4096 > /dev/null 2>&1
    rm -f $M/nets/tmp_${N}_score.bin; last=$n
    echo "$(date +%H:%M) $(tail -1 eval/rung.txt)"
    [ "$n" -ge "$MAXF" ] && exit 0
  fi
  pgrep -f "jointx.sh $N " > /dev/null || { echo "$(date +%H:%M) trainer of $N gone, stop"; exit 0; }
  sleep 60
done
