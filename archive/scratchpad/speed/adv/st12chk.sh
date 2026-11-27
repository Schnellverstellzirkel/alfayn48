#!/bin/bash
# architecture agent 2026-11-26: st12chk.sh [GAMES]: byte check of the st12i_c0.99 arm (runs/player_st12c99.conf: the live conf with
# st12i read from lean_exits/st12i_c0.99 and luck_v34 for G2048_U6LOG records). GAMES games (250) from own26880 seed 1 against the
# cached control's trace. Then the board-list mode (luck_v36c, G2048_BLIST=5:live) gives the live and the arm masks and moves on the
# boards where a game leaves the control, and the live player's move on every table-5 board the arm played.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; D=$A/st12c; B=$A/luck_v36c; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST
POOL=$M/pools/own/own26880.bin; CT=$M/traces/base/c_a81d905e0877_own26880_5790_1; G=${1:-250}
rm -rf "${D:?}"; mkdir -p $D/rec
PLAYER_CONF=runs/player_st12c99.conf G2048_U6LOG=$D/rec:5 runs/player.sh $G 1 $D/arm.out $POOL --first 0 --trace $D/arm.tr | tail -1
grep -h "luck | memory" $D/arm.log | tail -1 | cut -c1-200
python3 - $D/arm.out $CT.out $G <<'PY'
import sys; a = open(sys.argv[1]).read().splitlines(); c = open(sys.argv[2]).read().splitlines()[:int(sys.argv[3])]
print(f"st12chk: out lines equal to the control's on {sum(x == y for x, y in zip(a, c))} of {len(a)} games")
PY
python3 $A/st12chk.py $D/arm.tr $CT.tr $D/rec $G $D || exit 3
n=$(( $(stat -c %s $D/div.bin) / 8 ))
PLAYER_CONF=$A/player_live_f32.conf G2048_BLIST=5:live PLAYER_BIN=$B runs/player.sh $n 20261125 $D/div_live.out $D/div.bin > /dev/null 2>&1
PLAYER_CONF=$A/player_st12c99_f32.conf G2048_BLIST=5:live PLAYER_BIN=$B runs/player.sh $n 20261125 $D/div_arm.out $D/div.bin > /dev/null 2>&1
n=$(( $(stat -c %s $D/vis.bin) / 8 )); ln -sf /dev/null $D/vis_live.out
PLAYER_CONF=$A/player_f256.conf G2048_BLIST=5:live PLAYER_BIN=$B runs/player.sh $n 20261125 $D/vis_live.out $D/vis.bin > /dev/null 2>&1
python3 - $D/vis_live.log $D/r.bin <<'PY'
import sys, re, struct; sys.path.insert(0, "/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv"); from trmv import mv
R = [x[2] for x in (m.split() for m in re.findall(r"blist \d+ [0-9a-f]{16} \d \d+ [01] \d+ \d+", open(sys.argv[1]).read())) if x[3] == "9" and any(mv(int(x[2], 16), d) != int(x[2], 16) for d in range(4))]
open(sys.argv[2], "wb").write(b"".join(struct.pack("<Q", int(b, 16)) for b in R)); print(f"st12chk: {len(R)} live boards without a move under load, played again at FLIGHT 32")
PY
m=$(( $(stat -c %s $D/r.bin) / 8 )); ln -sf /dev/null $D/r.out
[ $m -gt 0 ] && PLAYER_CONF=$A/player_live_f32.conf G2048_BLIST=5:live PLAYER_BIN=$B runs/player.sh $m 20261125 $D/r.out $D/r.bin > /dev/null 2>&1 && cat $D/r.log >> $D/vis_live.log
python3 $A/st12chk2.py $D $G
echo "st12chk end $(date +%H:%M)"
