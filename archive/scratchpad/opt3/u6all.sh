#!/bin/bash
# data agent 2026-11-25: does any closure reach architecture's uni6x misses (268 boards: reference path, not shadowed)? uni6x closure from all
# 5,691 arrivals at 30720 (after sq8y, uni8q, st11k), floor 2^-30.3 (2^-17.8 per arrival as cut D), every expanded board dumped with its kind,
# and the kind-0 mask dump for a store E. Then the miss boards by kind, and E's 9-byte file with visits.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; M=/mnt/steamlibrary/g2048math; cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=$M/nets/j11_ema_f94.bin
env CLOS_FIRST=$M/blkz/sq8y,$M/blkz/uni8q,$M/blkz/st11k CLOS_FLOOR=30.3 CLOS_DUMP=$S/u6all_dump.bin CLOS_MASKDUMP=$S/u6m_E.bin:30.3 /usr/bin/time -f "%e s %M KB" target/release/repr_closurem $M/blkz/uni6x $S/u6_entry.bin 100000 | grep -v "^  earlier"
python3 - <<PY
import numpy as np
q = np.fromfile('$S/u6miss_ref.u64', dtype='<u8'); c = np.fromfile('$S/u6miss_ref.costly', dtype='u1').astype(bool)
d = np.memmap('$S/u6all_dump.bin', dtype=np.dtype([('b','<u8'),('w','<f8'),('k','u1')]), mode='r'); kind = np.full(len(q), 255, np.int16); need = np.zeros(len(q))
for i in range(0, len(d), 20000000):
    x = np.array(d[i:i+20000000]); m = np.isin(x['b'], q)
    for b, w, k in zip(x['b'][m], x['w'][m], x['k'][m]): j = np.searchsorted(q, b); kind[j] = min(kind[j], k) if kind[j] != 255 else k; need[j] = max(need[j], w)
print(len(d), 'dumped boards; the 268 miss boards (unique', len(np.unique(q)), '):')
for k in sorted(set(kind.tolist())): s = kind == k; print('  kind', k if k != 255 else 'not reached', ':', int(s.sum()), 'boards (costly', int((s & c).sum()), ', free', int((s & ~c).sum()), ')' + ('' if k == 255 else ', need 2^-x median %.1f' % np.median(-np.log2(need[s]))))
PY
rm -f $S/u6all_dump.bin
python3 $S/mask9c.py $S/u6m_E.bin 30.3 $S/u6m_E.mask9 && rm $S/u6m_E.bin
df -h / | tail -1
