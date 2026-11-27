#!/bin/bash
# list-width slope of the 32512 squeeze: solve A on uni8q's list without the lightest 1% / 5% of closure mass, ledger on the same arrivals
SQ=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; D=$SQ/slope; cd /home/amipo/workspace/Glass-of-water/g2048
TR=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000; L=/mnt/steamlibrary/g2048math/tgt_lean/release/exitvis
python3 $D/slope.py pools || exit 1
for q in 1 5; do echo "== drop $q%"
  /usr/bin/time -f "%e s %M KB" target/release/repr_probeu 8 $D/pool_drop$q.bin --smin 32512 --min 1 --dup 10 --scap 32848 --u16 --probe $SQ/bracket/keys.u64 $D/A_drop$q.bin 2>&1 | grep -E "^G = |^probe|solved|KB"
  python3 $D/slope.py fill $q
  for f in A_drop${q}_zero A_drop$q A_full_on_drop$q; do echo "-- ledger on $f"; $L ledger2 $D/$f.bin -- ${TR}_1.tr ${TR}_2.tr ${TR}_3.tr 2>&1 | grep -E "^12000 games|^all: " | cut -c1-260; done
  rm -f $D/A_drop${q}_zero.bin $D/A_full_on_drop$q.bin
done
echo "slope $(date +%H:%M)" > $D/slope.done
