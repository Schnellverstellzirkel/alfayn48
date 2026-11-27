#!/bin/bash
# the card through the night (coordinator 23:10): (1) rung 4 from empty, seeds 30003 30004, paired with the rung-3 traces; (2) rung 5 cost, then rung 5 against rung 4, 3 seeds from the 16384 pool, adoption rule; (3) more empty-board pairs
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; T=$M/traces; P=$M/pools/leaf_f94_16384.bin
log() { echo "- Networks agent $(date +%H:%M): $*" >> JOURNAL.md; }
fit() { python3 runs/luckfit.py $1 --pair $2 2>&1 | tail -1; }
pass() { python3 - "$1" <<'PY'
import re,sys
s=sys.argv[1]; m=re.search(r'luck-adjusted ([+-][0-9.]+) \+- ([0-9.]+) \| plain ([+-][0-9.]+) \+- ([0-9.]+)',s)
la,lae,pl,ple=map(float,m.groups()); print('yes' if pl>ple and la>=0 else 'no')
PY
}
pr() { runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 PLAYER_CONF=$1 bash runs/player.sh "${@:2}" > $S/night_q.txt 2>&1; }
dfc() { a=$(df --output=avail -BG /mnt/steamlibrary | tail -1 | tr -dc 0-9); [ $a -lt 30 ] && { log "df: only $a GB free on /mnt; the night chain stops."; exit 1; }; }
# (1)
for sd in 30003 30004; do dfc
  pr runs/player.conf 500 $sd $S/r4e_$sd.out $S/pool_start.bin
  r=$(fit $T/whole_s$sd.out $S/r4e_$sd.out); echo "seed $sd: $r" >> $S/r4e_fit.txt; log "whole player rung 4 from empty, seed $sd (500 games, paired with the rung-3 traces), rung 4 minus rung 3: $r"
done
cat $T/whole_s3000{1,2,3,4}.out > $S/r4e_base4.out; cat $S/r4e_3000{1,2,3,4}.out > $S/r4e_test4.out
r=$(fit $S/r4e_base4.out $S/r4e_test4.out); h=$(python3 runs/luckfit.py $S/r4e_test4.out --line 2>&1 | tail -1)
log "**whole player rung 4 minus rung 3 from empty, 2,000 pairs (seeds 30001 to 30004): $r. Rung 4 alone over the 2,000 games: $h**"
# (2) rung 5: cost on 100 games, then 3 seeds of 1,000 from the 16384 pool against the rung-4 arms of seeds 7 8 9 (same binary, pool and seeds)
t0=$(date +%s); pr $S/player_r5.conf 100 7 $S/r5_cost.out $P; t5=$(( $(date +%s) - t0 ))
log "rung 5 (rung 4 plus 7-ply at zero empty cells, --plyempty 0:7,1:6,2:5 --cprob 0.05) costs $t5 s for 100 games from the 16384 pool on the flight, against about 65 s for rung 4 (646 s per 1,000)."
[ $t5 -gt 400 ] && { log "rung 5 costs more than 6 times rung 4; it is not run on 3 seeds tonight (the coordinator decides)."; R5=no; } || R5=run
if [ $R5 = run ]; then
  for sd in 7 8 9; do dfc
    pr $S/player_r5.conf 1000 $sd $S/r5_test_$sd.out $P
    r=$(fit $S/r4_test_$sd.out $S/r5_test_$sd.out); echo "seed $sd: $r" >> $S/r5_fit.txt; log "whole player, rung 5 minus rung 4, seed $sd (1,000 pairs from the 16384 pool, flight): $r"
  done
  cat $S/r4_test_{7,8,9}.out > $S/r5_base_all.out; cat $S/r5_test_{7,8,9}.out > $S/r5_test_all.out
  r=$(fit $S/r5_base_all.out $S/r5_test_all.out); echo "all: $r" >> $S/r5_fit.txt; ok=$(pass "$r")
  log "**whole player, rung 5 minus rung 4, seeds 7 to 9 pooled (3,000 pairs from the 16384 pool): $r. Adoption rule (plain above one error, luck-adjusted not negative): $ok.**"
  if [ $ok = yes ]; then
    python3 - <<'PY'
p='runs/player.conf'; s=open(p).read(); a='RULE="--plyempty 0:6,1:6,2:5 --cprob 0.05"'
assert s.count(a)==1
s=s.replace(a,'# rung 5 since the night of 2026-11-20 (networks agent, coordinator\'s adopt rule; JOURNAL): 7-ply at zero empty cells on rung 4.\n# Rung 4 was RULE="--plyempty 0:6,1:6,2:5 --cprob 0.05".\nRULE="--plyempty 0:7,1:6,2:5 --cprob 0.05"'); open(p,'w').write(s)
PY
    log "rung 5 is adopted in runs/player.conf (RULE --plyempty 0:7,1:6,2:5 --cprob 0.05, dated comment). Rung 4 stays available as \$S/player_r4b.conf."
    printf '%s\n' '. runs/player.conf' 'RULE="--plyempty 0:6,1:6,2:5 --cprob 0.05"' > $S/player_r4b.conf
  fi
fi
# (3) more empty-board pairs while the night lasts: rung 5 against rung 4 from empty on seeds 30001 to 30004 if adopted, else rung 4 against rung 3 on new seeds
if [ "$ok" = yes ]; then
  for sd in 30001 30002 30003 30004; do dfc
    pr runs/player.conf 500 $sd $S/r5e_$sd.out $S/pool_start.bin
    r=$(fit $S/r4e_$sd.out $S/r5e_$sd.out); echo "seed $sd: $r" >> $S/r5e_fit.txt; log "whole player rung 5 minus rung 4 from empty, seed $sd (500 pairs): $r"
  done
  cat $S/r4e_3000{1,2,3,4}.out > $S/r5e_base.out; cat $S/r5e_3000{1,2,3,4}.out > $S/r5e_test.out
  log "**whole player rung 5 minus rung 4 from empty, 2,000 pairs: $(fit $S/r5e_base.out $S/r5e_test.out). Rung 5 alone: $(python3 runs/luckfit.py $S/r5e_test.out --line 2>&1 | tail -1)**"
else
  for sd in 30005 30006 30007 30008; do dfc
    pr $S/player_r3.conf 500 $sd $S/r3e_$sd.out $S/pool_start.bin; pr $S/player_r4b2.conf 500 $sd $S/r4e_$sd.out $S/pool_start.bin
    r=$(fit $S/r3e_$sd.out $S/r4e_$sd.out); echo "seed $sd: $r" >> $S/r4e_fit.txt; log "whole player rung 4 minus rung 3 from empty, seed $sd (500 pairs): $r"
  done
  cat $T/whole_s3000{1,2,3,4}.out $S/r3e_3000{5,6,7,8}.out > $S/r4e_base8.out; cat $S/r4e_3000{1,2,3,4,5,6,7,8}.out > $S/r4e_test8.out
  log "**whole player rung 4 minus rung 3 from empty, 4,000 pairs (seeds 30001 to 30008): $(fit $S/r4e_base8.out $S/r4e_test8.out)**"
fi
log "the night chain ends."
echo done
