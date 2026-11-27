#!/bin/bash
# rung 4's neighbours: (n1) plus 3:5, (n2) --cprob 0.02. Cost and win rate on 100 games, then 3 seeds of 1,000 from the 16384 pool against the rung-4 arms r4_test_{7,8,9}.out; a pass is read from empty on seeds 30001 to 30008 against r4e_SEED.out
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; P=$M/pools/leaf_f94_16384.bin
log() { echo "- Networks agent $(date +%H:%M): $*" >> JOURNAL.md; }
fit() { python3 runs/luckfit.py $1 --pair $2 2>&1 | tail -1; }
pass() { python3 - "$1" <<'PY'
import re,sys
m=re.search(r'luck-adjusted ([+-][0-9.]+) \+- ([0-9.]+) \| plain ([+-][0-9.]+) \+- ([0-9.]+)',sys.argv[1]); la,lae,pl,ple=map(float,m.groups()); print('yes' if pl>ple and la>=0 else 'no')
PY
}
pr() { runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 PLAYER_CONF=$1 bash runs/player.sh "${@:2}" > $S/nb_q.txt 2>&1; }
for arm in n1 n2; do
  [ $arm = n1 ] && N="rung 4 plus 3:5 (5-ply at three empty cells too)" || N="rung 4 at --cprob 0.02"
  t0=$(date +%s); pr $S/player_$arm.conf 100 7 $S/${arm}_cost.out $P; tc=$(( $(date +%s) - t0 ))
  w=$(grep -o '32768 [0-9.]*% +- [0-9.]*' $S/${arm}_cost.log | head -1)
  log "$N: cost $tc s for 100 games from the 16384 pool on the flight (rung 4 about 65 s); win-rate check on those games: $w (rung 4 about 77%)."
  wr=$(echo "$w" | grep -o '[0-9.]*%' | head -1 | tr -d %); if [ $(python3 -c "print(1 if $wr < 62 else 0)") = 1 ]; then log "$N fails the win-rate check; not run further."; continue; fi
  [ $tc -gt 650 ] && { log "$N costs more than 10 times rung 4; not run on 3 seeds tonight."; continue; }
  for sd in 7 8 9; do pr $S/player_$arm.conf 1000 $sd $S/${arm}_$sd.out $P
    r=$(fit $S/r4_test_$sd.out $S/${arm}_$sd.out); echo "$arm seed $sd: $r" >> $S/nb_fit.txt; log "$N minus rung 4, seed $sd (1,000 pairs from the 16384 pool): $r"; done
  cat $S/r4_test_{7,8,9}.out > $S/nb_base.out; cat $S/${arm}_{7,8,9}.out > $S/nb_${arm}_all.out
  r=$(fit $S/nb_base.out $S/nb_${arm}_all.out); ok=$(pass "$r"); echo "$arm all: $r ($ok)" >> $S/nb_fit.txt
  log "**$N minus rung 4, 3,000 pairs from the 16384 pool: $r. Adoption rule: $ok.**"
  if [ $ok = yes ]; then
    for sd in 30001 30002 30003 30004 30005 30006 30007 30008; do pr $S/player_$arm.conf 500 $sd $S/${arm}e_$sd.out $S/pool_start.bin
      r=$(fit $S/r4e_$sd.out $S/${arm}e_$sd.out); echo "$arm empty $sd: $r" >> $S/nb_fit.txt; log "$N minus rung 4 from empty, seed $sd (500 pairs): $r"; done
    cat $S/r4e_300{01,02,03,04,05,06,07,08}.out > $S/nbe_base.out; cat $S/${arm}e_300{01,02,03,04,05,06,07,08}.out > $S/nbe_${arm}.out
    log "**$N minus rung 4 from empty, 4,000 pairs: $(fit $S/nbe_base.out $S/nbe_${arm}.out)**"
  fi
done
log "rung 4 neighbour chain ends."
echo done
