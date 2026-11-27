#!/bin/bash
# sliding squeeze with the safe goal (MATH.md, Proposition 29), G = 9, after runs/sq3chain.sh has finished
cd /home/amipo/workspace/Glass-of-water/g2048
while kill -0 2481014 2>/dev/null; do sleep 30; done
nice -n 10 target/release/sq3l 9 prob safe probe eval/sqentry_top14_1ply.hex probeout eval/sq3l_probe_safe9.txt policy /mnt/steamlibrary/g2048math/sq3_safe9.pol 2>> eval/sq3l_safe.err >> eval/sq3l_safe.txt
