#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_exit
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_keep PLAYER_CONF=$S/tech_frozen_0113.conf
N=$(( $(stat -c %s $S/vm_exit.bin) / 8 ))
PLAYER_DROP=rel_st11j runs/player.sh $N 5 $D/norel.out $S/vm_exit.bin --pstop 2 --trace $D/norel.tr --tracex > $D/norel.txt 2>&1
$S/tech_env.sh $S/tech_luck_keep /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 1 1 4 --score $D/boards.txt --scorecut --plyempty 0:6,1:6,2:5 --cprob 0.05 > $D/search4.out 2> $D/search4.err
python3 - <<'PY'
import numpy as np, sys
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'); import mx_cmp2 as X
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_exit'
def first_after(f):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]; return [int(d[a + 1]) for a in st]
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def cornered(b): c = cells(b); m = max(c); return any(c[i] == m for i in (0, 3, 12, 15))
F = first_after(D + '/full.tr'); R = first_after(D + '/norel.tr'); S4 = []
for l in open(D + '/search4.out'):
    p = l.split('|'); b = int(p[0].split()[0], 16); sc = [None if v == 'nan' else float(v) for v in p[1].split()]
    d = max((d for d in range(4) if sc[d] is not None), key=lambda d: sc[d]); S4.append(sum(int(v) << (4 * i) for i, v in enumerate(X.slide_board(cells(b), d))))
n = len(F)
print(f"without the relabelled st11j: exit on {100*sum(not cornered(x) for x in R)/n:.1f}%, same move as the whole player on {100*sum(a == b for a, b in zip(F, R))/n:.1f}%")
print(f"4-ply search alone: exit on {100*sum(not cornered(x) for x in S4)/n:.1f}%, same move as the whole player on {100*sum(a == b for a, b in zip(F, S4))/n:.1f}%, same as the player without st11j on {100*sum(a == b for a, b in zip(R, S4))/n:.1f}%")
PY
grep -h "umaskrel\|relabel" $D/full.log | head -2 | cut -c1-250
