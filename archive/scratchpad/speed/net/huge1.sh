#!/bin/bash
# huge1.sh: vbpipe (pipe form off) in four page modes, alternated twice: shared 4 KiB, shared MADV_HUGEPAGE, private 4 KiB, private MADV_HUGEPAGE
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_TTBITS=14 G2048_LCBITS=16
for pass in 1 2; do for mode in shared4k sharedhuge private4k privatehuge; do
  case $mode in shared4k) E="G2048_NETSHARE=1";; sharedhuge) E="G2048_NETSHARE=1 G2048_NETHUGE=1";; private4k) E="G2048_NETSHARE=0";; privatehuge) E="G2048_NETSHARE=0 G2048_NETHUGE=1";; esac
  echo "== pass $pass $mode ($E)"; env $E $S/crate_target/release/vbpipe $M/nets/j11_ema_f94.bin 8x6 $M/pools/leaf_f94_16384.bin 256 200 3 2>&1 | grep -v "^--fold"
done; done
