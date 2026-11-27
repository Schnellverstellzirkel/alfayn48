#!/bin/bash
# techniques agent: the 512 step, three formations one after another; df check on /mnt before each (needs 45 GB free)
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_form
for f in "row 4 5" "blka 2 6" "blkb 8 9"; do set -- $f
  fr=$(df --output=avail -BG /mnt/steamlibrary | tail -1 | tr -dc 0-9); echo "$(date +%H:%M) $1: /mnt free ${fr} GB" >> df512.txt
  if [ "$fr" -lt 45 ]; then echo "$1: skipped, /mnt has ${fr} GB free" > out512_$1.txt; continue; fi
  /usr/bin/time -f "peak %M kB wall %e s" ./lay st512_$1.txt $2 9 640 $3 /mnt/steamlibrary/g2048math/tech_lay/s512_$1 3 > out512_$1.txt 2> err512_$1.txt
  grep "start value" err512_$1.txt | awk '{print $3}' > vals512_$1.txt
  rm -rf /mnt/steamlibrary/g2048math/tech_lay/s512_$1
done
