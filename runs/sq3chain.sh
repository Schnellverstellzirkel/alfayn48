#!/bin/bash
# sliding squeeze, probability mode, G = 6..9 (eval/sq3l.txt)
cd /home/amipo/workspace/Glass-of-water/g2048
P=eval/sqentry_top14_1ply.hex
for g in 6 7 8; do nice -n 10 target/release/sq3l $g prob 2>> eval/sq3l.err >> eval/sq3l.txt; done
nice -n 10 target/release/sq3l 9 prob strict probe $P probeout eval/sq3l_probe_strict9.txt 2>> eval/sq3l.err >> eval/sq3l.txt
nice -n 10 target/release/sq3l 9 prob probe $P probeout eval/sq3l_probe_slide9.txt policy /mnt/steamlibrary/g2048math/sq3_prob9.pol 2>> eval/sq3l.err >> eval/sq3l.txt
