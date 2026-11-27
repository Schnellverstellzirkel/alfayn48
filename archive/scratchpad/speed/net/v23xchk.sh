#!/bin/bash
# v23xchk.sh (architecture agent, 2026-11-23): luck_v23x = merged live src (luck_v23) + G2048_MAXLAMD + G2048_PLYSUME (crate23), stand-in bytes
# against the checked binaries: nothing set = live (d_live), D 2000 = luck_g1hd (d_2kf), fb on the 16384 pool = luck_fill (f_fb).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live6.conf G2048_FAKEGPU=1 PLAYER_BIN=$N/luck_v23x
same() { cmp -s $N/$1.out $N/$2.out && echo "$3: same bytes" || echo "$3: DIFFERENT"; }
bash runs/player.sh 30 41 $N/x_off.out $M/pools/entry_28672.bin > /dev/null 2>&1; same x_off d_live "v23x nothing set against live"
G2048_MAXLAMD=2000 bash runs/player.sh 30 41 $N/x_2k.out $M/pools/entry_28672.bin > /dev/null 2>&1; same x_2k d_2kf "v23x D 2000 against luck_g1hd"
G2048_PLYSUME=0:2 bash runs/player.sh 6 41 $N/x_fb.out $M/pools/leaf_f94_16384.bin --plysum 20480:28672:1 > /dev/null 2>&1; same x_fb f_fb "v23x fb against luck_fill"
