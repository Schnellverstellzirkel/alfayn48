#!/bin/bash
# architecture agent 2026-11-25: f12build2.sh SRC OUT: a free12 best-move store from one of data's 10-byte policy files
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; T=$A/f12b_$$.bin
python3 - $1 $T <<'PY'
import sys, numpy as np
r = np.fromfile(sys.argv[1], dtype=[('k', '<u8'), ('a', 'u1'), ('e', 'u1')])
assert ((r['a'] >= 1) & (r['a'] <= 14)).all() and (np.diff(r['k']) > 0).all()
o = np.zeros(len(r), dtype=[('k', '<u8'), ('a', 'u1')]); o['k'] = r['k']; o['a'] = r['a']; o.tofile(sys.argv[2]); print(sys.argv[1], len(r), 'records')
PY
cd /home/amipo/workspace/Glass-of-water/g2048; $S/speed/target_live_tape/release/chainstore maskbuild $2 $T | tail -1; rm -f "${T:?}"; md5sum $2
