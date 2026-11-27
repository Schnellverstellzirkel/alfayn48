#!/bin/bash
# paired 1-ply checks of later w64e75 snapshots, same 2000 games as w64check.sh
cd /home/amipo/workspace/Glass-of-water/g2048
for w in w64e75_t7200 w64e75_t10800; do
  nice -n 15 target/release/eval weights/$w.bin 8x6 2000 424242 1 --out eval/w64_$w.csv > eval/w64_$w.txt 2>/dev/null
done
python3 - <<'PY'
import csv
from math import comb
def load(f): return {int(r['game']):int(r['max_exp']) for r in csv.DictReader(open(f))}
a=load('eval/w64_main8_e75M.csv')
for w in ['w64e75_t3600','w64e75_t7200','w64e75_t10800']:
    b=load('eval/w64_%s.csv'%w)
    x=sum(1 for g in a if a[g]>=15 and b[g]<15); y=sum(1 for g in a if a[g]<15 and b[g]>=15); n=x+y; k=min(x,y)
    print("%s %.2f%% vs e75M %.2f%%  p=%.4f"%(w,100*sum(v>=15 for v in b.values())/len(b),100*sum(v>=15 for v in a.values())/len(a),min(1,2*sum(comb(n,j) for j in range(k+1))/2**n)))
PY
