#!/bin/bash
# architecture agent 2026-11-26 07:50: Lean's per-sum re-solve of uni6x (sq/lean_exits/uni6x_sb64, bands64.txt exit values).
# (1) uchk byte check of runs/player_u6sb64.conf (table 3) on 250 games from own26880 seed 1. (2) The pool of the 29 admitted exit boards
# (cal6.py, 1,000 exits weighted by visits), played by the live player: the real win against the band value the solve used.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM
bash $A/uchk.sh runs/player_u6sb64.conf 3 u6sb64 250
P=$M/u6log/cal/admitpool.bin
python3 $A/cal6.py $S/sq/census/admit_uni6x_sb64.bin $P 1000 1
PLAYER_CONF=$A/player_f256.conf bash runs/player.sh 1000 20261126 $M/u6log/cal/admitpool.out $P | tail -2
python3 - $P <<'PY'
import sys, numpy as np; v = np.fromfile(sys.argv[1] + ".v", dtype="<f4")
print(f"u6sb: band value of the admitted exits: mean {np.nanmean(v):.4f}, min {np.nanmin(v):.4f}, max {np.nanmax(v):.4f}")
PY
echo "u6sb end $(date +%H:%M)"
