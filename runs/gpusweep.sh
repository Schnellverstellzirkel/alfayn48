#!/bin/bash
# Throughput sweep of the GPU trainer on the 11-table joint setup (journal 2026-11-11). The kernel is bound by memory
# latency (GPU memory controller 24% busy), so the lever is the number of games in flight per multiprocessor:
# fewer registers per thread (G2048_MAXREG) lets more warps reside. Each row: one 45 s run on a scratch copy of the
# weights (weights/jb.bin), mean of the million positions per second after the first 10 s.
# Usage: gpusweep.sh "MAXREG GAMES STEPS [CDEF BLOCK SHARED ATOMIC RATE LOWDIGIT]" ...
# MAXREG 0 = the compiler's choice. CDEF = extra compiler options, comma separated, or - for none (for example
# -DBATCH,-DIDXMASK=0xFFF). BLOCK = threads per block (128). SHARED = shared memory asked per block (60000 = one block
# per multiprocessor). ATOMIC 1 = atomic updates. RATE = learning rate of the late tables (default 0.00015625; use 0
# with -DIDXMASK, where every game hits the same rows and real updates run away to NaN). LOWDIGIT = device layout of
# the tables (train_gpu G2048_LOWDIGIT), - for the file layout. A tenth field 1 = no learning (G2048_NOLEARN: the
# kernel then reads the four afterstates only, no value of the previous afterstate and no update).
cd /home/amipo/workspace/Glass-of-water/g2048
L=/home/amipo/workspace/evolutionSimulator/target/gpu.lock
S=24576,28672,30720,31744,32256,32512,32768; T=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
for cfg in "$@"; do
  set -- $cfg; R=$1; G=$2; ST=$3; C=${4:--}; B=${5:-128}; SH=${6:-0}; AT=${7:-0}; RT=${8:-0.00015625}; LD=${9:--}; NL=${10:-0}
  [ "$NL" = 1 ] && export G2048_NOLEARN=1 || unset G2048_NOLEARN
  [ "$LD" = - ] && unset G2048_LOWDIGIT || export G2048_LOWDIGIT=$LD
  [ "$C" = - ] && unset G2048_CDEF || export G2048_CDEF=$C
  export G2048_BLOCK=$B G2048_SHARED=$SH
  [ "$R" = 0 ] && unset G2048_MAXREG || export G2048_MAXREG=$R
  rm -f runs/jb.csv
  G2048_NET=8x6 G2048_STAGES=11 G2048_SUMSPLIT=$S G2048_TIGHT=3 G2048_TMAP=$T G2048_A2MASK=2044 G2048_ALPHA2=$RT \
    G2048_NOSAVE=1 G2048_RESTART=1 G2048_POOLFILE=/mnt/steamlibrary/g2048math/pools/train16k_s9001_16384.bin G2048_POOLCROSS=1 G2048_ENDWIN=1 G2048_LATEONLY=1 \
    flock -s $L target/release/train_gpu jb 45 $G 0.000000000001 $AT $ST > runs/jb.log 2>&1
  u=$(nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits | head -n 1)
  awk -F, -v r=$R -v g=$G -v st=$ST -v c="$C block $B shared $SH atomic $AT rate $RT lowdigit $LD nolearn $NL $(grep -o 'regs/spill ([0-9, ]*)' runs/jb.log)" 'NR > 1 && $1 >= 10 { s += $10; n++ } END { if (n) printf "maxreg %3d | games %7d | steps %4d | %6.2f M positions per second (%d samples) %s\n", r, g, st, s / n, n, c; else printf "maxreg %3d | games %7d | steps %4d | no sample: see runs/jb.log\n", r, g, st }' runs/jb.csv
done
