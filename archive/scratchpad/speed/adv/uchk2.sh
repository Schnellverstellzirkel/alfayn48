#!/bin/bash
# architecture agent 2026-11-26 11:50: uchk2.sh ARMCONF TABLE NAME POOL SEED CTL [GAMES] (uchk.sh with the pool, seed and control trace as arguments)
# uchk.sh ARMCONF TABLE NAME [GAMES]: byte check of a one-table mask swap (the arm conf differs from the
# live conf by --umask table TABLE and a luck_v34+ BIN). GAMES (250) from own26880 seed 1 with G2048_U6LOG records of the table and a
# trace, against the cached control's --tracex trace; the live masks on the arm's table boards from the board-list mode (luck_v36c).
# Then st12chk4.py (every game equals the control up to a board of the table where the masks differ) and st12moves.py (moves a game).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; B=$A/luck_v36c; M=/mnt/steamlibrary/g2048math
ARM=$1; TB=$2; D=$A/chk_$3; G=${7:-250}; SEED=$5
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT
POOL=$M/pools/own/$4.bin; CT=$6
rm -rf "${D:?}"; mkdir -p $D/rec
PLAYER_CONF=$ARM G2048_U6LOG=$D/rec:$TB runs/player.sh $G $SEED $D/arm.out $POOL --first 0 --trace $D/arm.tr | tail -1
python3 - $D <<'PY'
import sys, glob, numpy as np; d = sys.argv[1]
r = np.concatenate([np.fromfile(f, dtype=np.dtype([("b", "<u8"), ("m", "u1"), ("d", "u1"), ("s", "u1"), ("t", "u1"), ("g", "<u4")])) for f in glob.glob(d + "/rec/u6_*.bin")])
np.unique(r["b"]).astype("<u8").tofile(d + "/vis.bin"); print(f"uchk: {len(r)} records, {len(np.unique(r['b']))} distinct boards")
PY
n=$(( $(stat -c %s $D/vis.bin) / 8 )); ln -sf /dev/null $D/vis_live.out
PLAYER_CONF=$A/player_f256.conf G2048_BLIST=$TB:live PLAYER_BIN=$B runs/player.sh $n 20261125 $D/vis_live.out $D/vis.bin > /dev/null 2>&1
python3 - $D/vis_live.log $D/r.bin <<'PY'
import sys, re, struct; sys.path.insert(0, "/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv"); from trmv import mv
R = [x[2] for x in (m.split() for m in re.findall(r"blist \d+ [0-9a-f]{16} \d \d+ [01] \d+ \d+", open(sys.argv[1]).read())) if x[3] == "9" and any(mv(int(x[2], 16), d) != int(x[2], 16) for d in range(4))]
open(sys.argv[2], "wb").write(b"".join(struct.pack("<Q", int(b, 16)) for b in R)); print(f"uchk: {len(R)} live boards without a move under load, played again at FLIGHT 32")
PY
m=$(( $(stat -c %s $D/r.bin) / 8 )); ln -sf /dev/null $D/r.out
[ $m -gt 0 ] && PLAYER_CONF=$A/player_live_f32.conf G2048_BLIST=$TB:live PLAYER_BIN=$B runs/player.sh $m 20261125 $D/r.out $D/r.bin > /dev/null 2>&1 && cat $D/r.log >> $D/vis_live.log
python3 $A/st12chk4.py $D $CT.tr $G | sed 's/st12chk4/uchk/'
python3 $A/st12moves.py $D/rec $D/vis_live.log $G | sed 's/st12moves/uchk/; s/st12i/table/g'
echo "uchk end $(date +%H:%M)"
