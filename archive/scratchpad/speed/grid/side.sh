#!/bin/bash
# side.sh: the arms (c) (eight tiles through the band) of the three bands, beside bands.sh, with the same boards and seeds
cd /home/amipo/workspace/Glass-of-water/g2048; SEED=77; D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/r40; R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/rails_v30; L=$D/log
B="$(sed 's/--stopat 15//' /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/BE40r.txt) --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/e40r2_avg_f.bin"
for spec in "1 28672 2" "2 30720 2" "3 31744 1"; do set -- $spec; k=$1; hi=$2; m=$3; arr=$D/s$k.arr; until [ -s $arr ] && [ -s $D/b$((k > 1 ? k - 1 : 1))a.cpu ]; do sleep 20; done
  n=$(( $(stat -c %s $arr) / 8 )); name=b${k}c
  /usr/bin/time -f "%U" -o $D/$name.cpu.tmp $R $(( n * m )) $((SEED + k + 1)) $B --ahead 8 --pcut 1e-2 --pool $arr --poolrep $m --stopsum $hi --gamelist $D/$name.list > $D/$name.out 2> $D/$name.err; mv $D/$name.cpu.tmp $D/$name.cpu
  echo "$name | $(cat $D/$name.cpu) CPU s | $(awk '{n++; a += $1} END {printf "%d of %d arrive (%.2f%%)", a, n, 100 * a / n}' $D/$name.list) | side" >> $L
done
