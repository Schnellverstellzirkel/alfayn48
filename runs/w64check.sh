#!/bin/bash
# after the first hourly snapshot of w64e75: paired 1-ply check vs main8_e75M on the same 2000 games
cd /home/amipo/workspace/Glass-of-water/g2048
until [ -f weights/w64e75_t3600.bin ]; do sleep 60; done
sleep 20
for w in main8_e75M w64e75_t3600; do
  nice target/release/eval weights/$w.bin 8x6 2000 424242 1 --out eval/w64_$w.csv > eval/w64_$w.txt 2>/dev/null
done
python3 - <<'PY'
import csv
from math import comb
def load(f): return {int(r['game']):int(r['max_exp']) for r in csv.DictReader(open(f))}
a=load('eval/w64_main8_e75M.csv'); b=load('eval/w64_w64e75_t3600.csv')
x=sum(1 for g in a if a[g]>=15 and b[g]<15); y=sum(1 for g in a if a[g]<15 and b[g]>=15); n=x+y; k=min(x,y)
print("e75M %.2f%%  w64 1h %.2f%%  only-e75M %d only-w64 %d  p=%.4f"%(100*sum(v>=15 for v in a.values())/len(a),100*sum(v>=15 for v in b.values())/len(b),x,y,min(1,2*sum(comb(n,j) for j in range(k+1))/2**n)))
PY
