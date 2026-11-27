#!/bin/bash
# architecture agent 2026-11-25: G2048_MSTORE self test on luck_cs11 (uni6x = --umask 3), 64 games from empty under the live conf, seed 81
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; B=$A/luck_cs11; N=64
PLAYER_BIN=$B runs/player.sh $N 81 $A/ms_off.out "" | tail -1
cmp $A/k_live_v26.out $A/ms_off.out && echo "flag off: same bytes as luck_v26"
python3 -c "
import numpy as np; o = np.zeros(1, dtype=[('b','<u8'),('v','<f4'),('w','<f4')]); o['b'] = 1; o['v'] = 1/15; o['w'] = 1; o.tofile('$A/ms1_L0.bin')"
$A/chainstore_cs11 build $A/ms1.cs "$A/ms1_L{L}.bin" "$A/none_{L}.bin" --code m4 --d 8 | tail -1 | cut -c1-160
G2048_MSTORE=$A/ms1.cs:3 G2048_MSCHECK=1 G2048_MSDUMP=1 PLAYER_BIN=$B runs/player.sh $N 81 $A/ms_dump.out "" | tail -1
cmp $A/ms_off.out $A/ms_dump.out && echo "check with the one-board store: same bytes as flag off"; grep -h "G2048_MSTORE" $A/ms_dump.log | cut -c1-330
python3 - $A/ms_dump.log $A/msd_L0.bin <<'PY'
import sys, numpy as np
d = {}
for l in open(sys.argv[1]):
    if l.startswith("msdump"): _, k, m = l.split(); k = int(k, 16); m = int(m); assert d.get(k, m) == m, "two masks"; d[k] = m
o = np.zeros(len(d), dtype=[('b','<u8'),('v','<f4'),('w','<f4')]); ks = sorted(d); o['b'] = ks; o['v'] = [d[k] / 15 for k in ks]; o['w'] = 1; o.tofile(sys.argv[2])
print(f"{len(d)} canonical boards where uni6x advises, masks {sorted(set(d.values()))}")
PY
$A/chainstore_cs11 build $A/msd.cs "$A/msd_L{L}.bin" "$A/none_{L}.bin" --code m4 --d 8 | tail -1 | cut -c1-200
G2048_MSTORE=$A/msd.cs:3 G2048_MSCHECK=1 PLAYER_BIN=$B runs/player.sh $N 81 $A/ms_chk.out "" | tail -1
cmp $A/ms_off.out $A/ms_chk.out && echo "check with the dumped store: same bytes as flag off"; grep -h "G2048_MSTORE" $A/ms_chk.log | cut -c1-330
G2048_MSTORE=$A/msd.cs:3 PLAYER_BIN=$B runs/player.sh $N 81 $A/ms_play.out "" | tail -1
cmp $A/ms_off.out $A/ms_play.out && echo "PLAY with the dumped store: same bytes as uni6x"; grep -h "G2048_MSTORE" $A/ms_play.log | cut -c1-330
rm -f "${A:?}/ms1.cs" "${A:?}/ms1_L0.bin" "${A:?}/msd_L0.bin"
echo "mstest end $(date +%H:%M)"
