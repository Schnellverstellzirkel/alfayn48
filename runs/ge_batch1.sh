#!/bin/bash
# 2-ply from the pool of fresh-16384 boards, every network on the same boards, game stops at its 32768
cd /home/amipo/workspace/Glass-of-water/g2048
for x in "combo_w64b /mnt/steamlibrary/g2048math/combo_w64b.bin" "c_main8late /mnt/steamlibrary/g2048math/nets/c_main8late.bin" "c_avg2 /mnt/steamlibrary/g2048math/nets/c_avg2.bin" "sibc1_t1790 weights/sibc1_t1790.bin" "c_sibc1avg3 /mnt/steamlibrary/g2048math/nets/c_sibc1avg3.bin" "c_sibc1avg4 /mnt/steamlibrary/g2048math/nets/c_sibc1avg4.bin" "s2oi_p1_end weights/s2oi_p1_end.bin" "s2oi_p2_a /mnt/steamlibrary/g2048math/nets/s2oi_p2_a.bin"; do set -- $x
  runs/ge.sh pool1_$1 $2 1 13969 --pool /mnt/steamlibrary/g2048math/pools/combo_w64b_16384.bin --stopwin > /dev/null
  runs/ge.sh pool2_$1 $2 2 13969 --pool /mnt/steamlibrary/g2048math/pools/combo_w64b_16384.bin --stopwin > /dev/null
done
