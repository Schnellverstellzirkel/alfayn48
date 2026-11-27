#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_form
for f in "row 4 5" "blka 2 6" "blkb 8 9"; do set -- $f
  /usr/bin/time -f "peak %M kB wall %e s" ./lay st512_$1.txt $2 9 640 $3 /mnt/steamlibrary/g2048math/tech_lay/c512_$1 3 count 2> errc512_$1.txt
  grep -E "forward done|peak" errc512_$1.txt; rm -rf /mnt/steamlibrary/g2048math/tech_lay/c512_$1
done
