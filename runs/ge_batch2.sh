#!/bin/bash
# After ge_batch1 (PID $1): averages of the high-rate snapshots at 1-ply, the value of a dead board inside the 2-ply
# search (MATH.md Lemma 65), then the 3-ply evaluator.
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math; P=$N/pools/combo_w64b_16384.bin; W=$N/combo_w64b.bin
tail --pid=$1 -f /dev/null
for t in s2oi_p1_avg4 s2oi_p1_avg2; do runs/ge.sh pool1_$t $N/nets/$t.bin 1 13969 --pool $P --stopwin; done
for d in -300000 -100000 -30000 30000 100000; do runs/ge.sh pool2_combo_deathv$d $W 2 13969 --pool $P --stopwin --deathv $d; done
runs/ge.sh pool3_combo_w64b $W 3 4096 --pool $P --stopwin
runs/ge.sh scratch3_combo_w64b $W 3 2048
