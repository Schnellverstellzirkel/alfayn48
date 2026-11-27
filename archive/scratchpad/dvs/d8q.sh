#!/bin/bash
# networks agent 2026-11-26: d8 (macroxue 2048b.v7 -d8 -R15 with its tables, MX_BOARDS mode) on a list of boards, P processes
# d8q.sh BOARDS_HEX_FILE OUT P
IN=$1; OUT=$2; P=${3:-4}; D=$(dirname $OUT); B=$(basename $OUT .txt)
cd /mnt/steamlibrary/g2048math/macroxue/run || exit 1
n=$(wc -l < $IN); per=$(( (n + P - 1) / P )); split -l $per -d -a 2 $IN $D/${B}_in_
for f in $D/${B}_in_*; do MX_NOSAVE=1 MX_BOARDS=$f ../bin/2048b.v7 -d8 -R15 -s 2 > $f.d8 2> $f.err & done; wait
grep -hE "^[0-9a-f]{16} [0-9a-f]{16} -?[0-9]+ [0-9]+$" $D/${B}_in_*.d8 > $OUT; echo "d8q: $(wc -l < $OUT) of $n boards answered"; rm -f $D/${B}_in_??
