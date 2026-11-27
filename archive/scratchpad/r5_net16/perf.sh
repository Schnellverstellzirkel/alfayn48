#!/bin/bash
# perf.sh LABEL KIND FILE STREAM MODE : counters per evaluation = (run with 3 passes - run with 0 passes) / 12,000,000
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_LOADFROM=30720 RAYON_NUM_THREADS=2
B=/home/amipo/workspace/Glass-of-water/g2048/target/release/net16bench
D=$(dirname $0)
label=$1; kind=$2; file=$3; st=$4; mode=$5
while [ $(free -g | awk 'NR==2{print $7}') -lt 6 ]; do sleep 5; done
EV=cycles:u,instructions:u,cache-misses:u,L1-dcache-load-misses:u
perf stat -x, -e $EV -o $D/p0.csv taskset -c 12,13 $B speed $kind $file $st $mode 0 > /dev/null 2>&1
perf stat -x, -e $EV -o $D/p3.csv taskset -c 12,13 $B speed $kind $file $st $mode 3 > $D/p3.out 2>&1
ns=$(grep -o '[0-9.]* ns per' $D/p3.out | cut -d' ' -f1); me=$(grep -o '[0-9.]* M eval' $D/p3.out | cut -d' ' -f1)
python3 - "$label" "$st" "$mode" "$ns" "$me" $D/p0.csv $D/p3.csv <<'PY'
import sys
label,st,mode,ns,me,f0,f3=sys.argv[1:8]
def rd(f):
    d={}
    for l in open(f):
        p=l.strip().split(',')
        if len(p)>3 and p[0].replace('.','').isdigit(): d[p[2]]=float(p[0])
    return d
a,b=rd(f0),rd(f3); n=12e6
g=lambda k:(b[k]-a[k])/n
print(f"{label:28s} stream {st} {mode:6s} {float(ns):7.1f} ns  {float(me):6.3f} M/s  cycles {g('cycles:u'):7.1f}  instr {g('instructions:u'):7.1f}  cache-miss {g('cache-misses:u'):6.2f}  L1d-miss {g('L1-dcache-load-misses:u'):6.2f}")
PY
