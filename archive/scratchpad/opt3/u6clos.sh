#!/bin/bash
# data agent 2026-11-25: composite eps-set closure of uni6x (asked after sq8y, uni8q, st11k, as in runs/player.conf) from the real arrivals at 30720.
# args: SAMPLE FLOOR TAG [dump]
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; M=/mnt/steamlibrary/g2048math; cd /home/amipo/workspace/Glass-of-water/g2048
D=""; [ "$4" = dump ] && D=$S/u6clos_$3.bin
echo "== sample $1, floor 2^-$2, tag $3"
env ${D:+CLOS_DUMP=$D} CLOS_FIRST=$M/blkz/sq8y,$M/blkz/uni8q,$M/blkz/st11k CLOS_SAMPLE=$1 CLOS_FLOOR=$2 RAYON_NUM_THREADS=${RAYON_NUM_THREADS:-1} /usr/bin/time -f "%e s %M KB" target/release/repr_closurec $M/blkz/uni6x $S/u6_entry.bin 100000
