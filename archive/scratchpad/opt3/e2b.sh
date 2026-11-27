#!/bin/bash
# data agent 2026-11-25: E2 again without the union (killed at 7 GB): keys of cut A, of the even games, and of their intersection; coverage on the odd
# games. Held by the union = A + even - both.
cd /home/amipo/workspace/Glass-of-water/g2048
python3 -c "
import numpy as np
a=np.memmap('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6m_A9999.u64',dtype='<u8',mode='r'); t=np.fromfile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6trace_even.u64',dtype='<u8'); i=np.searchsorted(a,t); i[i>=len(a)]=len(a)-1; x=t[np.asarray(a[i])==t]
x.tofile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6trace_even_inA.u64'); print(len(t),'even-game keys,',len(x),'of them in cut A')"
env G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin CLOS_FIRST=/mnt/steamlibrary/g2048math/blkz/sq8y,/mnt/steamlibrary/g2048math/blkz/uni8q,/mnt/steamlibrary/g2048math/blkz/st11k CLOS_SKIP=2:30720 target/release/repr_tracecov /mnt/steamlibrary/g2048math/blkz/uni6x /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6m_A9999.u64,/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6trace_even.u64,/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6trace_even_inA.u64 /mnt/steamlibrary/g2048math/traces/r4_s300*.bin | grep -E "games|key file"
