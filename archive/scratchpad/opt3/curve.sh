#!/bin/bash
# data agent 2026-11-24: errors a game of tech A's tree rules on the probability-weighted closure (closp_adv.bin).
set -e; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
R=/mnt/steamlibrary/g2048math/techA; G=/home/amipo/workspace/Glass-of-water/g2048
python3 -c "
import numpy as np
r=np.memmap('$S/closp_adv.bin',dtype=[('b','<u8'),('w','<f8')],mode='r'); o=open('$S/closp_adv.u64','wb')
for i in range(0,len(r),1<<22): o.write(np.ascontiguousarray(r['b'][i:i+(1<<22)]).tobytes())
print(len(r),'boards')"
/usr/bin/time -f 'gaps %e s %M KB' python3 $S/gaps.py $S/closp_adv.bin 256 > $S/gaps.txt 2>&1; head -1 $S/gaps.txt
for T in t4096 t16384; do
  /usr/bin/time -f "ruleapply %e s %M KB" $R/target/release/ruleapply $R/rule/$T /mnt/steamlibrary/g2048math/blk/uni8q $S/closp_adv.u64 $S/closp_adv.$T --leaf $S/closp_adv.$T.leaf
  RB=$(du -cb $R/rule/$T/{nodes.txt,exc.bin,cls.bin} | tail -1 | cut -f1)
  echo "== $T (rule files $RB bytes)"; RULE_BYTES=$RB /usr/bin/time -f "maskcurve %e s %M KB" $G/target/release/repr_maskcurve /mnt/steamlibrary/g2048math/blkz/uni8q $S/closp_adv.bin $S/closp_adv.$T
done
# gate leaves of t4096 (tech A): reach mass and errors a game inside them
for g in gate1000 gate3000; do python3 -c "
import numpy as np
r=np.memmap('$S/closp_adv.bin',dtype=[('b','<u8'),('w','<f8')],mode='r'); d=np.memmap('$S/closp_adv.t4096',dtype='u1',mode='r'); l=np.memmap('$S/closp_adv.t4096.leaf',dtype='<u2',mode='r')
ids=np.loadtxt('/mnt/steamlibrary/g2048math/techA/rule/t4096g/$g.txt',dtype=int).ravel(); ob=open('$S/gw_$g.bw','wb'); od=open('$S/gw_$g.dir','wb')
for i in range(0,len(r),1<<22):
    m=np.isin(l[i:i+(1<<22)],ids); ob.write(np.ascontiguousarray(r[i:i+(1<<22)][m]).tobytes()); od.write(np.ascontiguousarray(d[i:i+(1<<22)][m]).tobytes())
"; echo "== t4096 $g leaves"; $G/target/release/repr_maskcurve /mnt/steamlibrary/g2048math/blkz/uni8q $S/gw_$g.bw $S/gw_$g.dir | head -3; done
rm -f $S/closp_adv.u64
