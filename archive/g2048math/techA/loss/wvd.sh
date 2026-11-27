#!/bin/bash
# techA/loss/wvd.sh: the veto arm of wv.sh 51 4 31744 again with G2048_WALLVETO_DUMP (every replaced lift printed), to read the lost pairs
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_MASKKEEP
T=/mnt/steamlibrary/g2048math/techA; O=$T/loss/wv; P=$O/arr31744_odd_x4.bin; G=$(( $(stat -c %s $P) / 8 ))
export PLAYER_BIN=$T/luck_t3w2 PLAYER_CONF=$T/surv/flight.conf ASP_FLIGHT=128
G2048_WALLVETO=31744 G2048_WALLVETO_DUMP=1 bash runs/player.sh $G 51 $O/vetod_51.out $P > /dev/null 2>&1
cmp -s <(cut -d' ' -f1-3 $O/vetod_51.out) <(cut -d' ' -f1-3 $O/veto31744_51.out) && echo "vetod: same games as the first veto run" || echo "vetod: DIFFERS from the first veto run"
grep -c "^wallveto game" $O/vetod_51.log
