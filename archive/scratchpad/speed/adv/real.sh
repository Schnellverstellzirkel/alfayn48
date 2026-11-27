#!/bin/bash
# architecture agent 2026-11-24: the real store from solve A's values (data's opt3/cut32512_plain9999_A.bin: u64 board, f64 value),
# u12 + fp20 (the play store) and f32 + fp32 (the reference), and the move check in check mode on N games from our32512.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
cd /home/amipo/workspace/Glass-of-water/g2048; P=$M/pools/our32512.bin; N=${1:-1000}; SEED=${2:-73}
python3 - "$O/cut32512_plain9999_A.bin" "$A/akeep_L0.bin" <<'PY'
import sys, numpy as np
r = np.fromfile(sys.argv[1], dtype=[('b', '<u8'), ('v', '<f8')]); print(f"{len(r)} boards with values, mean {r['v'].mean():.5f}, at 0: {(r['v'] == 0).mean():.4f}, at 1: {(r['v'] == 1).mean():.4f}")
o = np.zeros(len(r), dtype=[('b', '<u8'), ('v', '<f4'), ('w', '<f4')]); o['b'] = r['b']; o['v'] = r['v']; o['w'] = 1.0; o.tofile(sys.argv[2])
PY
$A/chainstore build $A/a_u12.cs "$A/akeep_L{L}.bin" "$A/none_{L}.bin" --code u12 --d 8 | tail -2
$A/chainstore build $A/a_f32.cs "$A/akeep_L{L}.bin" "$A/none_{L}.bin" --code f32 --d 8 | tail -2
ls -la $A/a_u12.cs $A/a_f32.cs
PLAYER_BIN=$A/luck_cs3 runs/player.sh $N $SEED $A/rc_off.txt $P | tail -1
for c in u12 f32; do G2048_CHAINSTORE=$A/a_$c.cs:1 G2048_CSCHECK=1 G2048_CSDUMP=1 PLAYER_BIN=$A/luck_cs3 runs/player.sh $N $SEED $A/rc_$c.txt $P | tail -1
  cmp $A/rc_off.txt $A/rc_$c.txt && echo "check mode $c: same bytes as flag off"; grep -h "G2048_CHAINSTORE" $A/rc_$c.log | cut -c1-500; done
