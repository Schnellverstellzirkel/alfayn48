#!/bin/bash
# Polyak averaging check: mean of 4 w64e75 snapshots against each snapshot, 1-ply, same 2000 games (seed 424242)
cd /home/amipo/workspace/Glass-of-water/g2048
M=/mnt/steamlibrary/g2048math
for w in w64e75_now2030 w64e75_avg4; do
  nice -n 15 target/release/eval $M/$w.bin 8x6 2000 424242 1 --out eval/w64_$w.csv > eval/w64_$w.txt 2>/dev/null
done
python3 - <<'PY'
import csv
from math import comb
def load(f): return {int(r['game']):int(r['max_exp']) for r in csv.DictReader(open(f))}
b=load('eval/w64_w64e75_avg4.csv')
def rate(d,e): return 100*sum(v>=e for v in d.values())/len(d)
print("avg4: 32768 %.2f%%  16384 %.2f%%"%(rate(b,15),rate(b,14)))
for w in ['w64e75_t3600','w64e75_t7200','w64e75_t10800','w64e75_now2030']:
    a=load('eval/w64_%s.csv'%w)
    out="%s: 32768 %.2f%% 16384 %.2f%%"%(w,rate(a,15),rate(a,14))
    for e in (15,14):
        x=sum(1 for g in a if a[g]>=e and b[g]<e); y=sum(1 for g in a if a[g]<e and b[g]>=e); n=x+y; k=min(x,y)
        out+="  | 2^%d: lost %d gained %d p=%.4f"%(e,x,y,min(1,2*sum(comb(n,j) for j in range(k+1))/2**n))
    print(out)
PY
