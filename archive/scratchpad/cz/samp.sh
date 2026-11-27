#!/bin/bash
# data agent: compressibility of frame files, 8 samples of 16 MB at spread offsets, zstd -3 and -19 per sample
M=/mnt/steamlibrary/g2048math/tb
for f in f94_f94_g9_14_13_12_11_10_9.pol f94_f94_g8_14_13_12_11_10_8.pol f94ch_f94_g7_14_13_12_11_10_9.val f94ch_f94c_g7_14_13_12_11_9_9.val; do
  sz=$(stat -c %s $M/$f); r3=0; r19=0; t=0
  for k in 1 2 3 4 5 6 7 8; do off=$(( sz / 9 * k / 16777216 )); dd if=$M/$f bs=16M skip=$off count=1 status=none > /tmp/cz_$$; 
    a=$(stat -c %s /tmp/cz_$$); b=$(zstd -3 -c /tmp/cz_$$ | wc -c); c=$(zstd -19 -c /tmp/cz_$$ | wc -c); t=$((t+a)); r3=$((r3+b)); r19=$((r19+c)); done
  rm -f /tmp/cz_$$; echo "$f: $(( sz >> 20 )) MB, zstd -3 $(echo "scale=3; $r3/$t" | bc), zstd -19 $(echo "scale=3; $r19/$t" | bc)"
done
