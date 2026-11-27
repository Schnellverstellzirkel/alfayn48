#!/bin/bash
# data agent: the loader's shared copy of f94 + each offset overlay against the derived checksum of the full file
O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ovl; export G2048_NETSHARE_DIR=$O/share2; mkdir -p $G2048_NETSHARE_DIR
for n in stg stg2 tgtp tgtm; do G2048_NETOVL=/mnt/steamlibrary/g2048math/ovl/${n}_f94.ovl $O/repr_ovlcopy /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 2>&1 | grep -v "^G2048_NETOVL: not"; rm -f $G2048_NETSHARE_DIR/*; done
