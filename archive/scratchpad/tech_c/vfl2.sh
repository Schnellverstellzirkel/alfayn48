#!/bin/bash
# second flight job in the slot: D's pre-exit pairs (survival over 2048 of tile sum), then the mid-gap screen pairs; ends by 18:58
C=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_c; END=1795197480; B=/mnt/steamlibrary/g2048math/bin/luck_v22
left() { echo $(( END - $(date +%s) )); }
[ $(left) -gt 240 ] && for s in A B; do $C/roll.sh $B $C/pk_ponr_$s.bin fponr_$s 528 303 7 0.01 --pafter --pstop 2048 --gpuflight 256; done
date +%H:%M:%S
for k in 00 01; do
  [ $(left) -gt 560 ] || break
  for s in A B; do $C/roll.sh $B $C/pk_mid${k}_$s.bin fmid${k}_$s 3200 404 7 0.01 --pafter --gpuflight 256; done
  date +%H:%M:%S
done
