#!/bin/bash
# one envfit run: fit.sh OUT_NET_OR_- DATA key=value...   (the table rule comes from the environment)
out=$1; data=$2; shift 2
exec target/release/envfit "$data" /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin "$out" "$@"
