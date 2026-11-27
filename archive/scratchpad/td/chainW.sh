#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
q() { runs/qrun.sh net 1 4 --gpu 1500 -- bash "$@"; }
until [ -s $S/td/gte_m_g9x_r5.log ]; do sleep 15; done
q $S/td/gte8.sh m_e16 $S/td/LE16.txt 0 1 $S/td/e16_raw.bin $S/td/pool_e16.bin > $S/td/gte_m_e16.log 2>&1
q $S/td/gte8.sh e16 $S/td/LE16.txt 6000000 6 $S/td/e16_raw.bin $S/td/pool_e16.bin --freeze 3 > $S/td/gte_e16.log 2>&1
q $S/td/gte.sh m_e16_r6 $S/td/LE16.txt 0 1 $S/td/e16.bin.r6 $S/td/pool_e16.bin > $S/td/gte_m_e16_r6.log 2>&1
q $S/td/gte.sh g16 $S/td/L16.txt 4000000 4 $S/td/g16_raw.bin $S/td/pool_late16c.bin --freeze 4 > $S/td/gte_g16.log 2>&1
q $S/td/gte.sh g12y $S/td/L12y.txt 4000000 4 $S/td/g12y_raw.bin $S/td/pool_late16b.bin --freeze 4 > $S/td/gte_g12y.log 2>&1
q $S/td/gte.sh g12x $S/td/L12.txt 20000000 4 $S/td/g12.bin.r6 $S/td/pool_late16b.bin --freeze 4 > $S/td/gte_g12x.log 2>&1
