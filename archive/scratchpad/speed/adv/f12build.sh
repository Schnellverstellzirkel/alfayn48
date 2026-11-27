#!/bin/bash
# architecture agent 2026-11-25: the free12 best-move store from data's f12pol_r0.bin (10-byte records: u64 key, u8 best, u8 near)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
python3 - <<'PY'
import numpy as np
S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
r = np.fromfile(f'{S}/opt3/f12pol/f12pol_r0.bin', dtype=[('k', '<u8'), ('a', 'u1'), ('e', 'u1')])
print(len(r), 'records; best values', np.unique(r['a'], return_counts=True), '; keys sorted and unique', bool((np.diff(r['k']) > 0).all()))
assert ((r['a'] >= 1) & (r['a'] <= 14)).all()
o = np.zeros(len(r), dtype=[('k', '<u8'), ('a', 'u1')]); o['k'] = r['k']; o['a'] = r['a']; o.tofile(f'{S}/speed/adv/f12_best9.bin')
PY
cd /home/amipo/workspace/Glass-of-water/g2048; /usr/bin/time -f "%e s %M KB" $S/speed/target_live_tape/release/chainstore maskbuild $M/mstore/f12_r0_best.cs $A/f12_best9.bin 2>&1 | tail -2
rm -f "${A:?}/f12_best9.bin"; ls -la $M/mstore/f12_r0_best.cs; md5sum $M/mstore/f12_r0_best.cs
