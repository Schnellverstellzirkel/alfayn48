#!/bin/bash
# After fvi_chain.sh: fvi5 = the student plays, the move it takes and the teacher's 2-ply move get the update.
# fvi6 = the same two updates, but the games follow the teacher's 2-ply move (the live rate is then the teacher's).
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math; P=$N/pools/combo_w64b_16384.bin
while ps -eo args | grep -q "^[t]arget/release/train_gpu fvi"; do sleep 5; done
runs/fvi_guard.sh fvi5 0.000015625 1500 600,1490 G2048_FVITOP=0
runs/fvi.sh fvi6 $N/combo_w64b.bin 0.000015625 900 300,890 4096 G2048_FVITOP=0 G2048_FVIPLAY=teacher
python3 runs/liverate.py runs/fvi6.log 60 | tail -n 16 > eval/fvi6_live.txt
for f in fvi5_t600 fvi5_t1490 fvi6_t300 fvi6_t890; do [ -f weights/$f.bin ] && runs/geq.sh pool1_$f weights/$f.bin 1 13969 --pool $P --stopwin; done
echo "fvi chain 2 done"
