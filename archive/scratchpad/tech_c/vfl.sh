#!/bin/bash
# flight slot: the large-gap late disagreements, 32 paired games a move, ply-7 continuation at cut 0.01; stops at the slot end
C=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_c; END=$1
for k in 00 01 02; do
  [ $(( $(date +%s) + 540 )) -ge $END ] && break
  n=$(( $(stat -c %s $C/pk_big${k}_A.bin) / 8 ))
  for s in A B; do $C/roll.sh /mnt/steamlibrary/g2048math/bin/luck_v22 $C/pk_big${k}_$s.bin vfl${k}_$s $n 202 7 0.01 --pafter --gpuflight 256; done
  date +%H:%M:%S
done
