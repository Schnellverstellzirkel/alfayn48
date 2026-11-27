#!/bin/bash
# data agent 2026-11-24: solve A's exact values on the plain 99.99% cut of the all-arrival 32512 closure, for architecture's play-time store.
# 1 the cut's key file (8,738,303 boards, sorted u64); 2 a check of repr_probeu against blku's old probe on the small A prime solve; 3 solve A probed on the cut, (u64 board, f64 value) records
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; B=/home/amipo/workspace/Glass-of-water/g2048/target/release/repr_probeu
cd /home/amipo/workspace/Glass-of-water/g2048; P=/mnt/steamlibrary/g2048math/pools/our32512.bin
[ -s $S/cut32512_plain9999.u64 ] || python3 -c "
import numpy as np
d=np.fromfile('$S/closm_uallf34_adv.bin',dtype=[('b','<u8'),('w','<f8')]); w=d['w']; o=np.argsort(-w,kind='stable'); cs=np.cumsum(w[o]); n=int(np.searchsorted(cs,0.9999*cs[-1]))+1
k=np.sort(d['b'][o[:n]]); assert len(np.unique(k))==n; k.astype('<u8').tofile('$S/cut32512_plain9999.u64'); print('cut', n, 'boards, lightest weight', w[o[n-1]], 'share', cs[n-1]/cs[-1])"
echo "== check on A prime (scap 32790)"; $B 8 $S/listAp_home.bin --smin 32512 --min 1 --dup 10 --scap 32790 --probe $P $S/probe_check_Ap.txt | grep "^probe"
if cmp -s $S/probe_check_Ap.txt $S/probe_listAp_home_32790.txt; then echo "check: identical to blku's probe"; else echo "check: DIFFERS from blku's probe"; exit 1; fi
echo "== solve A on the cut"; /usr/bin/time -f "%e s %M KB" $B 8 $S/listA_uni8q.bin --smin 32512 --min 1 --dup 10 --scap 32848 --u16 --probe $S/cut32512_plain9999.u64 $S/cut32512_plain9999_A.bin 2>&1 | grep -v "^   fami\|tile sum"
