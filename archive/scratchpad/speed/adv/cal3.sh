#!/bin/bash
# architecture agent 2026-11-26: CPU rate of x19x values on Lean's 17.9M exit afterstates of uni6x at 30720, sorted by key (as given) and
# re-sorted by the centre cells 5, 6, 9, 10; load time; the two value lists must be the same values permuted.
A=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv; M=/mnt/steamlibrary/g2048math; L=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/cal/exits_30720.u64; O=$M/u6log/cal
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
python3 - $L $O/exits_30720_centre.u64 <<'PY'
import sys, numpy as np; b = np.fromfile(sys.argv[1], dtype="<u8"); c = lambda i: (b >> np.uint64(4 * i)) & np.uint64(15)
k = (c(5) << np.uint64(12)) | (c(6) << np.uint64(8)) | (c(9) << np.uint64(4)) | c(10); o = np.lexsort((b, k)); b[o].tofile(sys.argv[2]); o.astype("<u4").tofile(sys.argv[2] + ".ord"); print("cal3: centre order written")
PY
for f in $L $O/exits_30720_centre.u64; do /usr/bin/time -f "cal3: wall %e s (load and values), %M KB" $A/archcal value $M/nets/x19x_ema.bin 8x6 $f $O/$(basename $f .u64).f32; done
python3 - $O/exits_30720.f32 $O/exits_30720_centre.f32 $O/exits_30720_centre.u64.ord <<'PY'
import sys, numpy as np; a = np.fromfile(sys.argv[1], dtype="<f4"); b = np.fromfile(sys.argv[2], dtype="<f4"); o = np.fromfile(sys.argv[3], dtype="<u4")
print(f"cal3: same values in both orders: {np.array_equal(a[o], b)}; V quantiles {np.percentile(a, [1, 10, 50, 90, 99]).round(0)}")
PY
