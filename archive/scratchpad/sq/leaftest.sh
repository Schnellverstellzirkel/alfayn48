#!/bin/bash
P3=""; P4=""; for c in 7 6 5 4; do P3="$P3 0:7,1:6,2:5,3:4,$c:3"; P4="$P4 0:8,1:7,2:6,3:5,$c:4"; done
python3 -c "
import numpy as np
d=np.fromfile('/mnt/steamlibrary/g2048math/lab_dump/row1_g4.bin',dtype=np.uint8).reshape(-1,31); p=d[:,0].astype(np.int64); x=d[:,3:7].copy().view('<u4')[:,0].astype(np.int64); v=d[:,7:11].copy().view('<f4')[:,0]
out=np.zeros(4*4**11,np.float32); out[p*4**11+x]=v; out.tofile('/mnt/steamlibrary/g2048math/lab_dump/leaf_g4_exact.f32'); print(len(d), 'records')"
RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_DUMP=/mnt/steamlibrary/g2048math/lab_dump/row1_g3l.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 3 1 $P3 > /dev/null
echo "== G=4, bag fallback replaced by the exact values through MINI_LEAF (expect the exact-fallback 0.998968)"; RAYON_NUM_THREADS=1 MINI_GOALCELL=7 MINI_PLAY=0 MINI_PLY=2 MINI_GAPFB=bag MINI_LEAF=/mnt/steamlibrary/g2048math/lab_dump/leaf_g4_exact.f32 MINI_SHIFTREF=/mnt/steamlibrary/g2048math/lab_dump/row1_g3l.bin /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 4 1 $P4 | grep "^play"
rm -f /mnt/steamlibrary/g2048math/lab_dump/row1_g3l.bin /mnt/steamlibrary/g2048math/lab_dump/leaf_g4_exact.f32
