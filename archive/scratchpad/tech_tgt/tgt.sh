#!/bin/bash
# techniques agent A, 2026-11-21: the open/tight level gap, paired. f94 against tgtp_f94 (+700 on tables 2 to 4) and tgtm_f94 (-700),
# whole player on the CPU, pool28672 entries 0 to 1999, seed 31, +3072, one binary for all arms, nets loaded privately.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_tgt; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_cls G2048_NETSHARE=0 PLAYER_CONF=$S/tech_frozen_0113.conf
python3 -c "d=open('$S/tech_feed/pool28672.bin','rb').read(); open('$D/pool.bin','wb').write(d[:2000*8])"
PLAYER_NET=$M/nets/j11_ema_f94.bin runs/player.sh 2000 31 $D/f94.out $D/pool.bin --pstop 3072 > $D/f94.txt 2>&1
for a in tgtp tgtm; do PLAYER_NET=$M/nets/${a}_f94.bin runs/player.sh 2000 31 $D/$a.out $D/pool.bin --pstop 3072 > $D/$a.txt 2>&1
  echo "$a minus f94: $(python3 runs/luckfit.py $D/f94.out --pair $D/$a.out | tail -1)" >> $D/result.txt; done
echo "tgtm minus tgtp: $(python3 runs/luckfit.py $D/tgtp.out --pair $D/tgtm.out | tail -1)" >> $D/result.txt
