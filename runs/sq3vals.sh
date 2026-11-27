#!/bin/bash
# safe goal game with policy and values files (MATH.md, Proposition 29), G = 8 then G = 9
cd /home/amipo/workspace/Glass-of-water/g2048
M=/mnt/steamlibrary/g2048math
nice -n 10 target/release/sq3l_vals 8 prob safe policy $M/sq3_safe8.pol values $M/sq3_safe8.val 2>> eval/sq3l_vals.err >> eval/sq3l_safe.txt
nice -n 10 target/release/sq3l_vals 9 prob safe probe eval/sqentry_top14_1ply.hex probeout eval/sq3l_probe_safe9.txt policy $M/sq3_safe9.pol values $M/sq3_safe9.val 2>> eval/sq3l_vals.err >> eval/sq3l_safe.txt
