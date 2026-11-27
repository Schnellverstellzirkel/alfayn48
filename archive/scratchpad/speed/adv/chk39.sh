#!/bin/bash
# architecture agent 2026-11-26: byte check of player_stack2.conf (stack1 + G2048_F12 certified store) against player_stack1.conf: 64 games
# from empty seed 81 and 250 games from own26880 seed 1, both with traces; every game equals stack1's or leaves it first on a board the
# store forced (G2048_F12DUMP lines).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM
for c in "64 81 -" "250 1 $M/pools/own/own26880.bin"; do set -- $c; P=$3; [ $P = - ] && P=""; T=k39_$2
  PLAYER_CONF=runs/player_stack1.conf bash runs/player.sh $1 $2 $A/${T}_s1.out "$P" --trace $A/${T}_s1.tr > /dev/null
  G2048_F12DUMP=1 PLAYER_CONF=runs/player_stack2.conf bash runs/player.sh $1 $2 $A/${T}_s2.out "$P" --trace $A/${T}_s2.tr > /dev/null
  python3 - $A/${T}_s1.tr $A/${T}_s2.tr $A/${T}_s2.log $1 <<'PY'
import sys, re, numpy as np
def games(f):
    t = np.fromfile(f, dtype="<u8"); z = np.flatnonzero(t == 0); s = np.concatenate([[0], z[:-1] + 1]); return [t[a:b] for a, b in zip(s, z)]
A, B = games(sys.argv[1]), games(sys.argv[2]); F = {int(m, 16) for m in re.findall(r"^f12 ([0-9a-f]{16}) ", open(sys.argv[3]).read(), re.M)}
same = ok = 0; bad = []
for g, (a, b) in enumerate(zip(A, B)):
    n = min(len(a), len(b)); k = np.flatnonzero(a[:n] != b[:n])
    if len(k) == 0 and len(a) == len(b): same += 1; continue
    k = int(k[0]) if len(k) else n; x = int(a[k - 1])
    if x in F: ok += 1
    else: bad.append((g, k, f"{x:016x}"))
print(f"chk39: {sys.argv[4]} games: {same} equal stack1, {ok} leave it first on a board the store forced, {len(bad)} elsewhere {bad[:5]}; {len(F)} distinct forced boards")
PY
  grep -h "G2048_F12\|f12 forced\|free12" $A/${T}_s2.log | grep -v "^f12 " | head -3 | cut -c1-200; done
echo "chk39 end $(date +%H:%M)"
