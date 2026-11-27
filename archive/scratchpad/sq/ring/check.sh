#!/bin/bash
# check.sh: blkud must give repr_probeu's values on the same list (solve A without its lightest 1%: 46 arrangements), byte for byte
SQ=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; T=/mnt/steamlibrary/g2048math/tgt_lean/release
/usr/bin/time -f "%e s %M KB" $T/blkud 8 $SQ/slope/pool_drop1.bin --smin 32512 --min 1 --dup 10 --scap 32848 --u16 --probe $SQ/bracket/keys.u64 $SQ/ring/chk_drop1.bin 2>&1 | grep -E "^G = |^probe|solved| KB"
python3 -c "
import numpy as np
a=np.fromfile('$SQ/slope/A_drop1.bin',dtype=[('b','<u8'),('v','<f8')]); b=np.fromfile('$SQ/ring/chk_drop1.bin',dtype=[('b','<u8'),('v','<f8')])
a.sort(order='b'); b.sort(order='b'); same=len(a)==len(b) and (a['b']==b['b']).all() and (a['v']==b['v']).all()
print('blkud against repr_probeu on the drop1 list:', len(a), len(b), 'identical' if same else 'DIFFERENT', float(np.abs(a['v']-b['v']).max()) if len(a)==len(b) else '')
open('$SQ/ring/check.ok','w').write('ok\n') if same else None"
