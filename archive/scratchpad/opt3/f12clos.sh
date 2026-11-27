#!/bin/bash
# data agent 2026-11-25: free12 closures with the fixed f94 rule (net loaded from 30720) from 1 in 10 of our r4 free12 arrivals,
# dumped, then the real-trace coverage of the other 9 in 10 games.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3
cd /home/amipo/workspace/Glass-of-water/g2048
python3 -c "
import numpy as np; r=np.load('$S/f12k_r4.npz'); e=r['entry']; x=e[np.arange(len(e))%10==0]; x.tofile('$S/f12_roots10.bin'); print(len(x),'roots')"
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
for x in "net 22" "net 26"; do set -- $x; echo "== rule $1 floor 2^-$2"
  env FREE_RULE=$1 CLOS_FLOOR=$2 CLOS_DUMP=$S/f12d_$1_$2.u64 timeout 3000 /usr/bin/time -f "%e s %M KB" target/release/repr_freeclos $S/f12_roots10.bin 100000
  python3 $S/f12cov.py dump $S/f12k_r4.npz $S/f12d_$1_$2.u64 10
done
