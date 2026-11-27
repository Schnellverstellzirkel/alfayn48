#!/bin/bash
# d4watch.sh: stop the four d4 fillers if /mnt falls under 45 GB free
P="3626881 3626882 3626883 3626884"
while :; do
  alive=0; for p in $P; do kill -0 $p 2>/dev/null && alive=1; done; [ $alive = 0 ] && exit 0
  f=$(df -BG --output=avail /mnt/steamlibrary | tail -1 | tr -dc 0-9)
  if [ "$f" -lt 45 ]; then echo "$(date +%H:%M) df $f GB: stopping d4 fillers"; for p in $P; do pkill -TERM -P $p; kill $p; done; exit 1; fi
  sleep 120
done
