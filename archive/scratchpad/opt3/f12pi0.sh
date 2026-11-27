#!/bin/bash
# data agent 2026-11-25 23:30: free12 policy iteration from the live player (coordinator 23:15), iteration 0. repr_freesolve6 round 0
# from the 562 roots at 2^-25, stop at tile sum 31744 (terminal = border table), every child outside R at the border, deviations
# opened once from on-policy states at weight 1/1024. Policy: f94 (no live moves yet). Output: the real boards of every decision
# state (f12pi/unk0.bin), split into luck pool files of 2M boards (f12pi/pool0_NNN.bin) for architecture's G2048_BLIST=3 live moves.
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12pi
FREE_MISSB=1 FREE_OPEN0=0.0009765625 FREE_STOP=31744 FREE_BORDER=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12_border.txt FREE_UNKNOWN=$D/unk0.bin CLOS_FLOOR=25 FREE_ROUNDS=1 FREE_RMAX=60000000 FREE_LMAX=10000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve6 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12pol/roots562.bin 100000 2>&1 | grep -v "^  round" | cut -c1-330
python3 -c "
import numpy as np
b = np.fromfile('$D/unk0.bin', dtype='<u8')
for i in range(0, len(b), 2000000): b[i:i + 2000000].tofile('$D/pool0_%03d.bin' % (i // 2000000))
print(len(b), 'boards in', (len(b) + 1999999) // 2000000, 'pool files')"
