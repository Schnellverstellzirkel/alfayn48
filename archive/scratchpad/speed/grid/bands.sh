#!/bin/bash
# bands.sh N SEED: on the table of record (forty stages with the 6-cell rectangle in the squeeze stages), each band alone from common boards, paired by
# board: (a) plain six tiles with 1e-2, (b) eight tiles with 1e-2 in the last quarter of the band, (c) eight tiles through the band.
# The common boards come from the plain run itself: 16384 pool to 24576 (N boards), then two games per arrival to 28672, two to 30720, one to 31744.
cd /home/amipo/workspace/Glass-of-water/g2048; N=$1; SEED=$2; D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/r40; R=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/rails_tight2; L=$D/log
B="$(sed 's/--stopat 15//' /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/BE40r.txt) --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/e40r2_avg_f.bin"
run() { name=$1; games=$2; seed=$3; shift 3; [ -s $D/$name.cpu ] && return; /usr/bin/time -f "%U" -o $D/$name.cpu.tmp $R $games $seed $B "$@" --gamelist $D/$name.list > $D/$name.out 2> $D/$name.err; mv $D/$name.cpu.tmp $D/$name.cpu
  echo "$name | $(cat $D/$name.cpu) CPU s | $(awk '{n++; a += $1} END {printf "%d of %d arrive (%.2f%%)", a, n, 100 * a / n}' $D/$name.list) | $(grep -h '^sched' $D/$name.err | cut -c1-120)" >> $L; }
run s1 $N $((SEED + 1)) --ahead 6 --pcut 1e-2 --pool /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../dump_v30_a4_min13.bin --poolmin 14 --poolmax 14 --stopsum 24576 --arrivals $D/s1.arr
band() { k=$1; lo=$2; hi=$3; m=$4; arr=$D/s$k.arr; n=$(( $(stat -c %s $arr) / 8 )); g=$(( n * m )); sd=$((SEED + k + 1)); P="--pool $arr --poolrep $m --stopsum $hi"
  run b${k}a $g $sd --ahead 6 --pcut 1e-2 $P --arrivals $D/s$((k + 1)).arr
  run b${k}b $g $sd --ahead 6 --pcut 1e-2 $P --carries $lo,$hi --nearlo 0 --nearhi 0.25 --midahead 6 --midpcut 1e-2 --hiahead 8 --hipcut 1e-2
  run b${k}c $g $sd --ahead 8 --pcut 1e-2 $P
  echo "band $lo to $hi ($n boards, $m games each): $(python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/bandpair.py $m $D/b${k}a.list $D/b${k}b.list $D/b${k}c.list | tr '\n' ';')" >> $L; }
band 1 24576 28672 2; band 2 28672 30720 2; band 3 30720 31744 1
