#!/bin/bash
# upper bracket of the 32512 stage: solve A with exits (unlisted arrangements) worth 1, probed on the same 18.4M boards as the ledger
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; O=$S/opt3; D=$S/sq/bracket
cd /home/amipo/workspace/Glass-of-water/g2048
[ -s $D/keys.u64 ] || python3 -c "
import numpy as np
k=np.unique(np.concatenate([np.fromfile('$O/'+f,dtype=[('b','<u8'),('v','<f8')])['b'] for f in ['cut32512_plain9999_A.bin','cut32512_eps9999_A.bin','cut32512_epsfringe_A.bin']]))
k.astype('<u8').tofile('$D/keys.u64'); print('keys', len(k))"
/usr/bin/time -f "%e s %M KB" target/release/repr_probeu 8 $O/listA_uni8q.bin --smin 32512 --min 1 --dup 10 --scap 32848 --u16 --outv 1 --probe $D/keys.u64 $D/A_outv1.bin 2>&1 | grep -v "^   fami\|tile sum"
echo "solved $(date +%H:%M)" > $D/run.done
