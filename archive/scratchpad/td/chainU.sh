#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
q() { runs/qrun.sh net 1 4 --gpu 1500 -- bash $S/td/gte.sh "$@"; }
q m_g9_4300k $S/td/L9.txt 0 1 $S/td/g9_4300k_raw.bin $S/td/pool_late16.bin > $S/td/gte_m_g9_4300k.log 2>&1
q m_g12_r6 $S/td/L12.txt 0 1 $S/td/g12.bin.r6 $S/td/pool_late16b.bin > $S/td/gte_m_g12_r6.log 2>&1
q m_g9x_r5 $S/td/L9.txt 0 1 $S/td/g9x.bin.r5 $S/td/pool_late16.bin > $S/td/gte_m_g9x_r5.log 2>&1
q g16 $S/td/L16.txt 4000000 4 $S/td/g16_raw.bin $S/td/pool_late16c.bin --freeze 4 > $S/td/gte_g16.log 2>&1
q g12y $S/td/L12y.txt 4000000 4 $S/td/g12y_raw.bin $S/td/pool_late16b.bin --freeze 4 > $S/td/gte_g12y.log 2>&1
q g12x $S/td/L12.txt 20000000 4 $S/td/g12.bin.r6 $S/td/pool_late16b.bin --freeze 4 > $S/td/gte_g12x.log 2>&1
