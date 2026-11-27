#!/bin/bash
# data agent 2026-11-25: the eps-set closure (every move of uni8q's eps set played) from all 5,839 arrivals of our32512, and its 99.99% need cut.
# 1 regression: the old mode must reproduce closm_uallf34_adv.bin; 2 a 10% sample in eps mode (time, memory); 3 the full eps closure with the need dump; 4 the cut key files
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
echo "== 1 old mode, all arrivals (regression)"; bash $S/closmany.sh 1 6000 34 regr dump 2>&1 | grep -v "^ *[0-9.]* *|"
python3 -c "
import numpy as np
a=np.fromfile('$S/closm_regr_adv.bin',dtype=[('b','<u8'),('w','<f8')]); b=np.fromfile('$S/closm_uallf34_adv.bin',dtype=[('b','<u8'),('w','<f8')])
ok = len(a)==len(b) and (a['b']==b['b']).all() and np.allclose(a['w'],b['w'],rtol=1e-9,atol=0); print('regression:', 'same boards and weights' if ok else 'DIFFERS', len(a), len(b))
import sys; sys.exit(0 if ok else 1)" || exit 1
rm -f $S/closm_regr_adv.bin
echo "== 2 eps mode, every 10th arrival"; CLOS_EPSSET=1 bash $S/closmany.sh 10 6000 34 eps10 nodump 2>&1 | grep -v "^ *[0-9.]* *|"
echo "== 3 eps mode, all arrivals"; CLOS_EPSSET=1 bash $S/closmany.sh 1 6000 34 epsall dump 2>&1 | grep -v "^ *[0-9.]* *|"
echo "== 4 cuts by need weight"; python3 -c "
import numpy as np
d=np.fromfile('$S/closm_epsall_adv.bin',dtype=[('b','<u8'),('w','<f8')]); w=d['w']; ws=np.sort(w)[::-1]; cs=np.cumsum(ws); old=np.fromfile('$S/cut32512_plain9999.u64',dtype='<u8')
print(len(d), 'boards dumped, need mass', cs[-1])
for f, tag in [(0.999, '999'), (0.9999, '9999')]:
    n=int(np.searchsorted(cs,f*cs[-1]))+1; t=ws[n-1]; sel=w>t; m=n-int(sel.sum()); sel[np.flatnonzero(w==t)[:m]]=True; k=np.sort(d['b'][sel]); assert len(k)==n
    k.astype('<u8').tofile('$S/cut32512_eps%s.u64' % tag); print(f, ':', n, 'boards, lightest need', t, ', holds', int(np.isin(old,k).sum()), 'of the', len(old), 'plain 99.99% keys')
"
