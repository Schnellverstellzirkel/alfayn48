#!/bin/bash
# u8xstore.sh [TABLE [NAME]] (data agent 2026-11-27 16:15, coordinator): the u8m_CD recipe on a new uni8q-family table (default u8x,
# lean_sq/u8x.where), into a mask store for G2048_MSTORE. Steps: cut C (closure from 1 in 10 arrivals at 31744, floor 2^-33.3) and cut D
# (closure from all 5,567 arrivals, floor 2^-29.5) in parallel, both with sq8y asked first and mask dumps; mask9 records of each (C all,
# D at 2^-29.5); their union (a board in both must carry the same mask); chainstore maskbuild (code m4: 4-bit mask, 28-bit fingerprint,
# 4.48 B a board); copy to M/mstore/NAME.cs. With WAIT=1 (default) it starts only when Lean's u8x pair read (pairu8x.py's line in
# lean_sq/u8x.log) is in, and only if the paired mean is 0 or above. Frozen tools in u8xstore/bin (repr_closurem of 11-25, the
# chainstore_cs12 that built u8m_CD.cs, mask9q.py = mask9.py's bytes in bounded memory, unionm9b.py). Env overrides for the stand-in test.
set -u
W=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u8xstore; B=$W/bin
M=/mnt/steamlibrary/g2048math; L=$M/lean_sq; G=/home/amipo/workspace/Glass-of-water/g2048
NAME=${2:-u8x_CD}; C_SAMPLE=${C_SAMPLE:-10}; C_FLOOR=${C_FLOOR:-33.3}; D_SAMPLE=${D_SAMPLE:-1}; D_FLOOR=${D_FLOOR:-29.5}
FIRST=${FIRST-$M/blkz/sq8y}; ENTRY=${ENTRY:-$W/u8_entry.bin}; OUT=${OUT:-$W/$NAME}; DEST=${DEST:-$M/mstore}; WAIT=${WAIT:-1}; VAL=${VAL:-62}; KEEP=${KEEP:-0}; PAIRLOG=${PAIRLOG:-$L/u8x.log}
mkdir -p $OUT; LOG=$OUT/run.log; cd $G; Q="bash runs/qrun.sh data"
log() { echo "$(date '+%m-%d %H:%M:%S') $*" >> $LOG; }
fail() { log "FAILED: $*"; exit 1; }
if [ $WAIT = 1 ]; then t0=$(date +%s); log "waiting for the u8x pair read in $PAIRLOG"
  until P=$(grep -o "u8x1 against u8x0 on [0-9]* entries at 31744: .*paired [+-][0-9.]* +- [0-9.]*" $PAIRLOG 2>/dev/null | tail -1) && [ -n "$P" ]; do
    [ $(( $(date +%s) - t0 )) -gt 86400 ] && fail "no pair read in 24 hours"; sleep 60; done
  x=$(echo "$P" | grep -o "paired [+-][0-9.]*" | awk '{print $2}'); log "pair read: $P"
  awk -v x="$x" 'BEGIN { exit !(x + 0 >= 0) }' || { log "paired $x is under 0: no store built"; exit 0; }
fi
TABLE=${1:-$(cat $L/u8x.where)}; [ -f $TABLE/meta.txt ] && [ -f $TABLE/arr.bin ] || fail "$TABLE is not a mask table"
fw=$(df -BG --output=avail $OUT | tail -1 | tr -dc 0-9); fd=$(df -BG --output=avail $DEST | tail -1 | tr -dc 0-9)
[ "$OUT" != "${OUT#/mnt}" ] && need=56 || need=46; [ $fw -ge $need ] || fail "work disk $fw GB free, needs $need (floor + 6)"
[ $fd -ge 51 ] || [ "$DEST" != "${DEST#/tmp}" ] || fail "store disk $fd GB free, needs 51"
log "start: TABLE $TABLE, C 1 in $C_SAMPLE at 2^-$C_FLOOR, D 1 in $D_SAMPLE at 2^-$D_FLOOR, first $FIRST, entries $ENTRY ($(( $(stat -c %s $ENTRY) / 8 )))"
clos() { $Q 2 2 --est $3 --value $VAL -- env CLOS_FIRST=$FIRST CLOS_SAMPLE=$1 CLOS_OFFSET=0 CLOS_FLOOR=$2 CLOS_MASKDUMP=$OUT/$4.bin:$2 \
          /usr/bin/time -f "%e s %M KB" $B/repr_closurem $TABLE $ENTRY 100000 > $OUT/$4.log 2>&1; echo "exit $?" >> $OUT/$4.log; }
clos $C_SAMPLE $C_FLOOR 1600 C & clos $D_SAMPLE $D_FLOOR 900 D & wait
for k in C D; do grep -q "^exit 0" $OUT/$k.log || fail "cut $k: $(tail -2 $OUT/$k.log | tr '\n' ' ')"; log "cut $k: $(grep -E ' s [0-9]+ KB' $OUT/$k.log) | $(grep '^decisions' $OUT/$k.log | grep -o '| all [0-9]*')"; done
for k in C D; do x=$([ $k = C ] && echo $C_FLOOR || echo $D_FLOOR)
  $Q 1 2 --est 300 --value $VAL -- python3 $B/mask9q.py $OUT/$k.bin $x $OUT/$k.mask9 >> $LOG 2>&1 || fail "mask9 $k"; [ $KEEP = 1 ] || rm -f $OUT/$k.bin; done
$Q 1 3 --est 120 --value $VAL -- python3 $B/unionm9b.py $OUT/CD.mask9 $OUT/C.mask9 $OUT/D.mask9 >> $LOG 2>&1 || fail "union"
$Q 1 7 --est 200 --value 61 -- /usr/bin/time -f "%e s %M KB" $B/chainstore maskbuild $OUT/$NAME.cs $OUT/CD.mask9 >> $LOG 2>&1 || fail "maskbuild"
grep -q "first 1000 read back" $LOG || fail "maskbuild read back"
cp $OUT/$NAME.cs $DEST/$NAME.cs || fail "copy"; log "store $DEST/$NAME.cs $(stat -c %s $DEST/$NAME.cs) bytes, md5 $(md5sum < $DEST/$NAME.cs | cut -c1-32)"
[ $KEEP = 1 ] || rm -f $OUT/C.mask9 $OUT/D.mask9; touch $OUT/done; log "done"
[ $WAIT = 1 ] && [ "${NOJOURNAL:-0}" = 0 ] && echo "- $(date +%H:%M) data agent: $NAME mask store built by u8xstore.sh (u8m_CD recipe on $TABLE): $(grep -o '[0-9]* boards, [0-9]* bytes ([0-9.]* a board)' $LOG | tail -1), $DEST/$NAME.cs; log $LOG." >> $G/JOURNAL.md
exit 0
