#!/bin/bash
# techniques agent A, 2026-11-22, for the networks agent: which unit plays the corner exit at the 16384 arrival (vm_exit.bin, 2,688 boards).
# One move from each board: the whole player, the player without frames, and the rung-4 search alone (--score --scorecut).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_exit
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_keep PLAYER_CONF=$S/tech_frozen_0113.conf
N=$(( $(stat -c %s $S/vm_exit.bin) / 8 ))
runs/player.sh $N 5 $D/full.out $S/vm_exit.bin --pstop 2 --trace $D/full.tr --tracex > $D/full.txt 2>&1
PLAYER_DROP=frames runs/player.sh $N 5 $D/nofr.out $S/vm_exit.bin --pstop 2 --trace $D/nofr.tr --tracex > $D/nofr.txt 2>&1
python3 -c "import struct; d=open('$S/vm_exit.bin','rb').read(); print(''.join(f'{b:016x}\n' for b in struct.unpack(f'<{len(d)//8}Q', d)), end='')" > $D/boards.txt
$S/tech_env.sh $S/tech_luck_keep /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 1 1 3 --score $D/boards.txt --scorecut --plyempty 0:6,1:6,2:5 --cprob 0.05 > $D/search.out 2> $D/search.err
python3 - <<'PY'
import numpy as np, sys
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'); import mx_cmp2 as X
D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_exit'
def first_after(f):
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]; return [(int(d[a]), int(d[a + 1])) for a in st]
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def cornered(b): c = cells(b); m = max(c); return any(c[i] == m for i in (0, 3, 12, 15))
F = first_after(D + '/full.tr'); N = first_after(D + '/nofr.tr')
S = []
for l in open(D + '/search.out'):
    p = l.split('|'); b = int(p[0].split()[0], 16); sc = [None if v == 'nan' else float(v) for v in p[1].split()]
    d = max((d for d in range(4) if sc[d] is not None), key=lambda d: sc[d]); S.append(sum(int(v) << (4 * i) for i, v in enumerate(X.slide_board(cells(b), d))))
n = len(F); ex_f = sum(not cornered(x) for b, x in F); ex_n = sum(not cornered(x) for b, x in N); ex_s = sum(not cornered(x) for x in S)
same = sum(a[1] == b[1] for a, b in zip(F, N)); same_s = sum(a[1] == x for a, x in zip(N, S))
print(f"{n} exit boards: the 16384 leaves its corner with the whole player on {ex_f} ({100*ex_f/n:.1f}%), without frames on {ex_n} ({100*ex_n/n:.1f}%), with the rung-4 search alone on {ex_s} ({100*ex_s/n:.1f}%). Whole player = no-frames player on {100*same/n:.1f}%; no-frames player = search alone on {100*same_s/n:.1f}%.")
PY
grep -h -E "frame|tbx" $D/full.log | head -3 | cut -c1-250
