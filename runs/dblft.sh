#!/bin/bash
# double learning fine-tune of main8_e75M, 64-bit weights, final rate, same game count as w64e75's first hour;
# then the paired 1-ply check on the same 2000 games as w64check.sh
cd /home/amipo/workspace/Glass-of-water/g2048
cp weights/main8_e75M.bin weights/dblft.bin
G2048_NET=8x6 G2048_W64=1 G2048_DOUBLE=1 G2048_MAXGAMES=3088168 flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock target/release/train_gpu dblft 20000 65536 0.000015625 > runs/dblft.log 2>&1
nice -n 15 target/release/eval weights/dblft.bin 8x6 2000 424242 1 --out eval/w64_dblft.csv > eval/w64_dblft.txt 2>/dev/null
python3 - <<'PY'
import csv
from math import comb
def load(f): return {int(r['game']):int(r['max_exp']) for r in csv.DictReader(open(f))}
a=load('eval/w64_w64e75_t3600.csv'); b=load('eval/w64_dblft.csv')
x=sum(1 for g in a if a[g]>=15 and b[g]<15); y=sum(1 for g in a if a[g]<15 and b[g]>=15); n=x+y; k=min(x,y)
print("w64 1h %.2f%%  double 1h-equivalent %.2f%%  only-w64 %d only-double %d  p=%.4f"%(100*sum(v>=15 for v in a.values())/len(a),100*sum(v>=15 for v in b.values())/len(b),x,y,min(1,2*sum(comb(n,j) for j in range(k+1))/2**n)))
PY
