#!/bin/bash
# paired 1-ply check of the 2 h late-network snapshot, alone and combined with the best early snapshot (seed 424242, 2000 games)
cd /home/amipo/workspace/Glass-of-water/g2048
until [ -f weights/s2w64_t7200.bin ] && [ $(( $(date +%s) - $(stat -c %Y weights/s2w64_t7200.bin) )) -gt 20 ]; do sleep 30; done
python3 - <<'PY'
import numpy as np
late=np.fromfile('weights/s2w64_t7200.bin',dtype=np.float32); n=late.size//2
for name,early in [('combo_w64b','weights/w64e75_t10800.bin'),('combo_w64c','/mnt/steamlibrary/g2048math/w64e75_avg4.bin')]:
    w=late.copy(); w[:n]=np.fromfile(early,dtype=np.float32); w.tofile('/mnt/steamlibrary/g2048math/%s.bin'%name)
PY
nice -n 15 target/release/eval weights/s2w64_t7200.bin 8x6 2000 424242 1 --out eval/s2_s2w64_t7200.csv > eval/s2_s2w64_t7200.txt 2>/dev/null
for w in combo_w64b combo_w64c; do
  nice -n 15 target/release/eval /mnt/steamlibrary/g2048math/$w.bin 8x6 2000 424242 1 --out eval/s2_$w.csv > eval/s2_$w.txt 2>/dev/null
done
python3 - <<'PY'
import csv
from math import comb
def load(f): return {int(r['game']):int(r['max_exp']) for r in csv.DictReader(open(f))}
def rate(d,e): return 100*sum(v>=e for v in d.values())/len(d)
def p(a,b,e):
    x=sum(1 for g in a if a[g]>=e and b[g]<e); y=sum(1 for g in a if a[g]<e and b[g]>=e); n=x+y; k=min(x,y)
    return "lost %d gained %d p=%.4f"%(x,y,min(1,2*sum(comb(n,j) for j in range(k+1))/2**n))
base=load('eval/s2_main8_combo.csv'); best=load('eval/s2_combo_w64.csv')
for w in ['s2w64_t3600','s2w64_t7200','combo_w64','combo_w64b','combo_w64c']:
    b=load('eval/s2_%s.csv'%w)
    print("%s: 32768 %.2f%% 16384 %.2f%% cond %.1f%% | vs old combo: %s | vs combo_w64: %s"%(w,rate(b,15),rate(b,14),100*rate(b,15)/rate(b,14),p(base,b,15),p(best,b,15)))
PY
