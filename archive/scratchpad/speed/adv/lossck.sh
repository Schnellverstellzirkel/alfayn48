#!/bin/bash
# architecture agent 2026-11-25: does the live player end games on a board that still has a move (the search returning no move under load,
# as on 3 of the bl600 boards)? One chunk from empty (luck_v26, live conf, seed 20261125, games 0 to 249) with --trace --tracex: the
# out must equal id_u_c0.out; then the last board of every lost game is checked for a legal move
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN G2048_MSTORE G2048_MSCHECK G2048_MSMISS G2048_BLIST
runs/player.sh 250 20261125 $A/lk_c0.out "" --first 0 --trace $A/lk_c0.tr --tracex > /dev/null || { echo "lossck FAILED"; exit 3; }
cmp -s $A/lk_c0.out $A/id_u_c0.out && echo "lossck: same bytes as id_u_c0.out" || echo "lossck: NOT the same bytes"
python3 - $A <<'PY'
import sys, struct; A = sys.argv[1]
exec(open(f"{A}/trmv.py").read())
w = open(f"{A}/lk_c0.tr", "rb").read(); v = struct.unpack(f"<{len(w) // 8}Q", w); G, cur = [], []
for x in v:
    if x == 0: G.append(cur); cur = []
    else: cur.append(x)
out = [l.split() for l in open(f"{A}/lk_c0.out")]; lost = [i for i in range(250) if out[i][0] == "0"]
alive = [i for i in lost if any(mv(G[i][-1], d) != G[i][-1] for d in range(4))]
print(f"lossck: {len(lost)} lost games, {len(alive)} of them end on a board with a legal move: {[(i, hex(G[i][-1])) for i in alive][:10]}")
PY
rm -f "${A:?}/lk_c0.tr"
