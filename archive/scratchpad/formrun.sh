#!/bin/bash
# --form block: same-bytes checks, the 29696 pool, then readings (i) f94 rung 3 and (ii) f94 rung 3 --form block from 29696 to 32768, seeds 7 8 9, flight
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
NB=$M/tgt_net/release/luck; P31=$M/pools/f94_3ply_31744.bin; R="--plyempty 0:5,1:5,2:5 --cprob 0.05"
pl() { local bin=$1 fl=$2; shift 2; if [ $fl = 0 ]; then export G2048_TTBITS=14 G2048_LCBITS=16; fi; env G2048_HUGE=0 PLAYER_CONF=$S/player_net.conf PLAYER_BIN=$bin PLAYER_PLY=4 bash runs/player.sh "$@"; }
G="runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 --"
log() { echo "- Networks agent $(date +%H:%M): $*" >> JOURNAL.md; }
# 0. techniques agent D's causal test (coordinator: after the rule arms, before this chain), launched here with D's own command
touch $S/dslot_open; log "GPU free for techniques D until $(date -d '+20 min' +%H:%M): D's --tfreeze 13:1:16384:1:24576 test (1,000 games from empty, seed 3, flight v20) is launched by my chain; the --form chain follows when it ends."
runs/qrun.sh tech 2 8 --gpu 6800 --shared f94:6 -- $S/tech_d/fjob.sh > $S/dslot_q.txt 2>&1
log "techniques D's --tfreeze job has ended (planner output in $S/dslot_q.txt); the --form chain starts."
# 1. off = same bytes as luck_flight (flight, 32 games from 31744)
$G bash -c "$(declare -f pl); S=$S; pl $S/luck_flight 1 32 5 $S/fm_ref.out $P31 $R --gpuflight 256" > $S/fm_q1.txt 2>&1
$G bash -c "$(declare -f pl); S=$S; pl $NB 1 32 5 $S/fm_new.out $P31 $R --gpuflight 256" > $S/fm_q2.txt 2>&1
cmp -s $S/fm_ref.out $S/fm_new.out && ok1=same || ok1=DIFFERENT
# 2. --form block: flight = CPU path (32 games)
$G bash -c "$(declare -f pl); S=$S; pl $NB 1 32 5 $S/fm_fl.out $P31 $R --form block --gpuflight 256" > $S/fm_q3.txt 2>&1
runs/qrun.sh net 3 10 --membound --shared f94:6 -- bash -c "$(declare -f pl); S=$S; pl $NB 0 32 5 $S/fm_cpu.out $P31 $R --form block --fold" > $S/fm_q4.txt 2>&1
cmp -s $S/fm_fl.out $S/fm_cpu.out && ok2=same || ok2=DIFFERENT
cmp -s $S/fm_fl.out $S/fm_new.out && ok3="does NOT act" || ok3=acts
log "--form block built (luck.rs, binary $NB). Off: $ok1 bytes as luck_flight (32 games, 31744 boards, rung 3, flight). On: flight and CPU path give $ok2 bytes, and the option $ok3."
[ $ok1 = same ] && [ $ok2 = same ] || exit 1
# 3. the 29696 pool: 3,000 games of f94 rung 3 from the 16384 boards, seed 11, first board at 29696 or more
[ -s $M/pools/r3_29696.bin ] || $G bash -c "$(declare -f pl); S=$S; pl $NB 1 3000 11 $S/fm_pool.out $M/pools/leaf_f94_16384.bin $R --dump 29696 $M/pools/r3_29696.bin --gpuflight 256" > $S/fm_q5.txt 2>&1
n=$(( $(stat -c %s $M/pools/r3_29696.bin) / 8 )); log "29696 pool: $n boards in $M/pools/r3_29696.bin (f94 rung 3 from the 16384 boards, seed 11)."
# 4. readings (i) and (ii) from the 976 first boards with a 16384 (tech_p16k.bin, rung-3 empty trace) to 32768, the window from 16384, --blockstat in both, seeds 7 8 9
n16=$(( $(stat -c %s $S/tech_p16k.bin) / 8 ))
for sd in 7 8 9; do
  $G bash -c "$(declare -f pl); S=$S; pl $NB 1 $n16 $sd $S/fm_i_$sd.out $S/tech_p16k.bin $R --blockstat --gpuflight 256" > $S/fm_qi_$sd.txt 2>&1
  $G bash -c "$(declare -f pl); S=$S; pl $NB 1 $n16 $sd $S/fm_ii_$sd.out $S/tech_p16k.bin $R --blockstat --form block:16384:32768 --gpuflight 256" > $S/fm_qii_$sd.txt 2>&1
  echo "seed $sd: $(python3 runs/luckfit.py $S/fm_i_$sd.out --pair $S/fm_ii_$sd.out 2>&1 | tail -1)" >> $S/fm_fit.txt
done
cat $S/fm_i_7.out $S/fm_i_8.out $S/fm_i_9.out > $S/fm_i_all.out; cat $S/fm_ii_7.out $S/fm_ii_8.out $S/fm_ii_9.out > $S/fm_ii_all.out
echo "all: $(python3 runs/luckfit.py $S/fm_i_all.out --pair $S/fm_ii_all.out 2>&1 | tail -1)" >> $S/fm_fit.txt
