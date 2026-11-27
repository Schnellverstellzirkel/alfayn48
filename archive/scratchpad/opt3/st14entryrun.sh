#!/bin/bash
# data agent 2026-11-25: st14 sizing from real arrivals at the 12288 entry (r4 traces), K 2^20.
# Round 0: list min 30, with the chain dump at 2^-33 and the chained cut. Rounds 1 to 6: add the closure's own exits that carry 90% of the
# out-of-list mass of the round before (cumulative), rerun. Stop when the out mass falls by less than 0.01 a root (the frame size is reported each round).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; T=/mnt/steamlibrary/g2048math/traces; D=$S/chain_entry30; R=$S/st14_entry_roots.bin
python3 $S/st14entry.py $R $T/r4_s30001.bin $T/r4_s30002.bin $T/r4_s30003.bin $T/r4_s30004.bin $T/r4_s30009.bin > $S/st14clos_entry30.txt 2>&1 || exit 1
summ() { local f=$1 r=$2; local arr=$(grep -o "[0-9]* listed" $f | head -1 | cut -d' ' -f1); local add=$(grep -o "added [0-9]*" $f | cut -d' ' -f2); local fam=$(grep -o "[0-9]* families" $f | head -1 | cut -d' ' -f1)
  local st=$(grep -o "frame: .*" $f | cut -d" " -f2,8 | tr ' ' '/'); local won=$(grep -o "won by the move [0-9.]*" $f | cut -d' ' -f5); local out=$(grep -o "out of the list [0-9][0-9.]*" $f | head -1 | cut -d' ' -f5)
  local ent=$(grep -o "entry band 12288: [0-9.]*" $f | cut -d' ' -f4); local ng=$(grep "^in stage, no gap" $f | grep -o "99.00%: [0-9]*\|99.90%: [0-9]*" | cut -d' ' -f2 | tr '\n' '/'); local all=$(grep "^in stage:" $f | grep -o "99.99%: [0-9]*" | cut -d' ' -f2)
  echo "round $r | listed $arr + added ${add:-0} | families $fam | states 12288/14336 $st | won $won | out $out | entry $ent | no-gap 99%/99.9% $ng | all in stage 99.99% $all" >> $S/st14ex_rounds.txt; echo $out; }
: > $S/st14ex_rounds.txt; : > $S/st14ex_add.u64
env CLOS_OUTDUMP=$S/st14ex_out_r0.bin bash $S/st14clos3.sh 30 1048576 $R $D:33 >> $S/st14clos_entry30.txt 2>&1
/usr/bin/time -f "%e s %M KB" /home/amipo/workspace/Glass-of-water/g2048/target/release/repr_chaincut $D > $S/st14chain_entry30.txt 2>&1; du -sh $D >> $S/st14chain_entry30.txt; rm -rf $D
prev=$(summ $S/st14clos_entry30.txt 0)
for r in 1 2 3 4 5 6; do
  python3 -c "
import numpy as np
o=np.fromfile('$S/st14ex_out_r$((r-1)).bin',dtype=[('a','<u8'),('m','<f8')]); cs=np.cumsum(o['m']); n=int(np.searchsorted(cs,0.9*cs[-1]))+1
old=np.fromfile('$S/st14ex_add.u64',dtype='<u8'); new=np.union1d(old,o['a'][:n]); new.astype('<u8').tofile('$S/st14ex_add.u64'); print('round $r: top', n, 'exits carry 90% of', cs[-1], '; list additions now', len(new))" >> $S/st14ex_rounds.txt
  env CLOS_ADDARR=$S/st14ex_add.u64 CLOS_OUTDUMP=$S/st14ex_out_r$r.bin bash $S/st14clos3.sh 30 1048576 $R > $S/st14ex_r$r.txt 2>&1
  out=$(summ $S/st14ex_r$r.txt $r); st=$(grep -o "frame: .*" $S/st14ex_r$r.txt | cut -d" " -f8)
  python3 -c "import sys; sys.exit(0 if ($prev - $out) >= 0.01 else 1)" || { echo "stop after round $r: out $prev -> $out, states from 14336 $st" >> $S/st14ex_rounds.txt; break; }
  prev=$out
done
