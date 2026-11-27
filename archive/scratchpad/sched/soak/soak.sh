#!/bin/bash
# client cost of a low job on the second thread of its core: the live player as a card client, 384 games from split28672
# seed 7, alone and with a CPU burner pinned to the job's second cpu at nice 19 and at nice 10. Prints wall time of the
# client and the CPU share the burner got.
cd /home/amipo/workspace/Glass-of-water/g2048; S=$(dirname $0); P=/mnt/steamlibrary/g2048math/pools/own/split28672.bin
C=$(taskset -pc $$ | sed 's/.*: //'); C2=$(echo $C | tr ',' '\n' | tail -1 | sed 's/.*-//'); echo "job cpus $C, burner on $C2"
run() { local tag=$1 nic=$2; local bp=""
  if [ "$nic" != none ]; then nice -n $nic taskset -c $C2 python3 -c 'x=0
while True: x=(x*1103515245+12345)&0xffffffff' & bp=$!; fi
  local t0=$(date +%s.%N); bash runs/player.sh 384 7 $S/$tag.out $P > /dev/null 2>&1; local w=$(echo "$(date +%s.%N) - $t0" | bc)
  local share=0; if [ -n "$bp" ]; then share=$(awk -v w=$w '{print ($14+$15)/100/w}' /proc/$bp/stat); kill $bp; wait $bp 2>/dev/null; fi
  echo "$tag: client wall $(printf %.0f $w) s, burner share $(printf %.2f $share) of a thread"; }
run alone none; run n19 19; run n10 10; run alone2 none
for t in n19 n10 alone2; do cmp -s $S/alone.out $S/$t.out && echo "$t bytes = alone" || echo "$t BYTES DIFFER"; done
