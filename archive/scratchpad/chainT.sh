#!/bin/bash
# after formrun: C's 30-minute flight slot, then the block-formation trainer b20 (6 h at most), CPU readings of snapshots at 1, 2, 4, 6 h
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
log() { echo "- Networks agent $(date +%H:%M): $*" >> JOURNAL.md; }
until grep -q "^all:" $S/fm_fit.txt 2>/dev/null || grep -q "form block built.*DIFFERENT" JOURNAL.md; do sleep 60; done
while ps -eo cmd | grep -q "^bash $S/holdB3.sh"; do sleep 30; done
touch $S/sslot_open; log "GPU free for the speed agent until $(date -d '+10 min' +%H:%M) (flight v22 card check: v20 against v22, 256 games of rung 3, then the full-player check); C's slot follows."
sleep 600; until [ $(nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits | head -1) -lt 1000 ]; do sleep 30; done
touch $S/cslot_open; log "GPU free until $(date -d '+30 min' +%H:%M) for techniques agent C's flight slot (30 minutes); the block trainer b20 starts after it."
sleep 1800
# wait until C's GPU job (if any) has left and the GPU is free
until [ $(nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits | head -1) -lt 1000 ]; do sleep 30; done
[ -f weights/b20.bin ] || cp $M/nets/j11_ema_f94.bin weights/b20.bin
T0=$(date +%s); log "block trainer b20 starts: f94 weights, G2048_FORM=block:16384:32768, tables 2 to 10 at 1.5625e-4, SROUND, restarts from pools/blk_32768.bin (corner-block boards of our rung-3 games), 6 h at most, saves every 30 min."
nohup runs/qrun.sh net 1 8 --gpu 5400 -- /bin/bash $S/jointF.sh b20 11 24576,28672,30720,31744,32256,32512,32768 3 5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 2044 0.00015625 21600 $M/pools/blk_32768.bin ATOMIC=1 G2048_SROUND=1 G2048_SAVE_EVERY=1800 G2048_FORM=block:16384:32768 > $S/b20_q.txt 2>&1 &
RB=$M/tgt_net/release/luck; [ -x $M/bin/luck_v22 ] && grep -q "networks agent: v22 passes" $S/b20_ctl 2>/dev/null && RB=$M/bin/luck_v22; log "b20 readings use $RB."
R="--plyempty 0:5,1:5,2:5 --cprob 0.05"; n16=$(( $(stat -c %s $S/tech_p16k.bin) / 8 ))
for h in 1 2 4 6; do
  until [ $(( $(date +%s) - T0 )) -ge $(( h * 3600 + 120 )) ] || grep -q "^b20 stopped" $S/b20_ctl 2>/dev/null; do sleep 60; done
  grep -q "^b20 stopped" $S/b20_ctl 2>/dev/null && break
  until [ $(( $(date +%s) - $(stat -c %Y weights/b20.bin) )) -ge 30 ]; do sleep 10; done; cp weights/b20.bin $M/distill/b20_h$h.bin
  for arm in plain form; do
    fa=""; [ $arm = form ] && fa="--form block:16384:32768"; ref=$S/fm_i_7.out; [ $arm = form ] && ref=$S/fm_ii_7.out
    runs/qrun.sh net 6 10 --membound --shared f94:6 -- env G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 PLAYER_CONF=$S/player_net.conf PLAYER_BIN=$RB PLAYER_PLY=4 PLAYER_FLIGHT=0 PLAYER_NET=$M/distill/b20_h$h.bin bash runs/player.sh $n16 7 $S/b20_h${h}_$arm.out $S/tech_p16k.bin $R --blockstat $fa --fold > $S/b20_qr_${h}_$arm.txt 2>&1
    echo "h$h $arm: $(python3 runs/luckfit.py $ref --pair $S/b20_h${h}_$arm.out 2>&1 | tail -1)" >> $S/b20_fit.txt
  done
  log "b20 at $h h (seed 7, 976 first boards with a 16384, rung 3 table-free, CPU path, b20 minus f94): $(grep "^h$h " $S/b20_fit.txt | tr '\n' ' ')"
  # keep only the newest snapshot and the one marked best
  for f in $M/distill/b20_h*.bin; do [ $f = $M/distill/b20_h$h.bin ] || grep -q "best $(basename $f)" $S/b20_ctl 2>/dev/null || rm -f $f; done
done
log "b20 reading chain ends."
