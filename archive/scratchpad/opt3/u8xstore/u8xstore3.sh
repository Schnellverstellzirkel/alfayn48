#!/bin/bash
# u8xstore3.sh [TABLE] (data agent 2026-11-27 16:36, coordinator 16:10; u8xstore2.sh with the work disk chosen after the pair read; u8xstore.sh with the closure order of stack6 and a second store):
# the u8m_CD recipe on a uni8q-family table (default u8x, lean_sq/u8x.where), with sqX and sq8y asked first as in stack6.
#   cut C: closure from 1 in 10 of the recipe's 5,567 arrivals at 31744, floor 2^-33.3      cut D: all 5,567, floor 2^-29.5
#   cut E: closure from 9 in 10 of Lean's 53,427 real arrivals (entry_E.bin), the same depth per arrival as D (floor 2^-32.61)
#   store 1 = C + D (u8x_CD.cs, like for like with u8m_CD)      store 2 = C + D + E (u8x_CDE.cs, the measured variant)
#   read: the MSMISS replay of each store on the 5,343 held-out arrivals (entry_hold.bin, 1 in 10 of Lean's, in none of the cuts' sets
#   by game), stack6 with TABLE at table 2. One JOURNAL line for the stores and one for the replay.
# WAIT=1 (default): starts when Lean's pair read (pairu8x.py's line in lean_sq/u8x.log) is in, and only if the paired mean is 0 or above.
# Frozen tools in u8xstore/bin. Env overrides are for the stand-in test.
set -u
W=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u8xstore; B=$W/bin
M=/mnt/steamlibrary/g2048math; L=$M/lean_sq; G=/home/amipo/workspace/Glass-of-water/g2048
C_SAMPLE=${C_SAMPLE:-10}; C_FLOOR=${C_FLOOR:-33.3}; D_SAMPLE=${D_SAMPLE:-1}; D_FLOOR=${D_FLOOR:-29.5}; E_SAMPLE=${E_SAMPLE:-1}; E_FLOOR=${E_FLOOR:-32.61}
FIRST=${FIRST-$L/sqX,$M/blkz/sq8y}; ENTRY=${ENTRY:-$W/u8_entry.bin}; ENTRY_E=${ENTRY_E:-$W/entry_E.bin}; HOLD=${HOLD:-$W/entry_hold.bin}; NHOLD=${NHOLD:-}
OUT=${OUT:-}; DEST=${DEST:-$M/mstore}; PRE=${PRE:-u8x}; WAIT=${WAIT:-1}; VAL=${VAL:-62}; PAIRLOG=${PAIRLOG:-$L/u8x.log}; JOURNAL=${JOURNAL:-$G/JOURNAL.md}
LOG=$W/u8xstore3.wait.$$.log; cd $G; Q="bash runs/qrun.sh data"
log() { echo "$(date '+%m-%d %H:%M:%S') $*" >> $LOG; }
fail() { log "FAILED: $*"; exit 1; }
if [ $WAIT = 1 ]; then t0=$(date +%s); log "waiting for the u8x pair read in $PAIRLOG"
  until P=$(grep -o "u8x1 against u8x0 on [0-9]* entries at 31744: .*paired [+-][0-9.]* +- [0-9.]*" $PAIRLOG 2>/dev/null | tail -1) && [ -n "$P" ]; do
    [ $(( $(date +%s) - t0 )) -gt 129600 ] && fail "no pair read in 36 hours"; sleep 60; done
  x=$(echo "$P" | grep -o "paired [+-][0-9.]*" | awk '{print $2}'); log "pair read: $P"
  awk -v x="$x" 'BEGIN { exit !(x + 0 >= 0) }' || { log "paired $x is under 0: no store built"; exit 0; }
fi
# work files (about 15 GB at the peak): the data disk if it keeps its floor of 50 GB, else / with its floor of 40 GB
if [ -z "$OUT" ]; then fm=$(df -BG --output=avail $M | tail -1 | tr -dc 0-9); fr=$(df -BG --output=avail $W | tail -1 | tr -dc 0-9)
  if [ $fm -ge 66 ]; then OUT=$M/chain/u8xstore_work; elif [ $fr -ge 56 ]; then OUT=$W/work; else echo "$(date) no disk: /mnt $fm GB, / $fr GB" >> $W/u8xstore3.nodisk; exit 1; fi; fi
mkdir -p $OUT; cat $LOG >> $OUT/run.log 2>/dev/null; LOG=$OUT/run.log
TABLE=${1:-$(cat $L/u8x.where)}; [ -f $TABLE/meta.txt ] && [ -f $TABLE/arr.bin ] || fail "$TABLE is not a mask table"
for d in ${FIRST//,/ }; do [ -f $d/meta.txt ] || fail "first table $d is missing"; done
for f in $ENTRY $ENTRY_E $HOLD $B/player_stack6.frozen.conf $M/bin/luck_v43b $B/repr_closurem $B/chainstore $B/mask9q.py $B/unionm9b.py $B/msmiss.sh; do [ -s $f ] || fail "$f is missing"; done
log "start: TABLE $TABLE, first $FIRST | C 1 in $C_SAMPLE at 2^-$C_FLOOR, D 1 in $D_SAMPLE at 2^-$D_FLOOR of $(( $(stat -c %s $ENTRY) / 8 )) | E 1 in $E_SAMPLE at 2^-$E_FLOOR of $(( $(stat -c %s $ENTRY_E) / 8 ))"
[ "${DRY:-0}" = 1 ] && { log "dry run: stop before the jobs"; exit 0; }
clos() { $Q 2 $6 --est $3 --value $VAL -- env CLOS_FIRST=$FIRST CLOS_SAMPLE=$1 CLOS_OFFSET=0 CLOS_FLOOR=$2 CLOS_MASKDUMP=$OUT/$4.bin:$2 \
           /usr/bin/time -f "%e s %M KB" $B/repr_closurem $TABLE $5 100000 > $OUT/$4.log 2>&1; echo "exit $?" >> $OUT/$4.log; }
m9() { grep -q "^exit 0" $OUT/$1.log || fail "cut $1: $(tail -2 $OUT/$1.log | tr '\n' ' ')"
  log "cut $1: $(grep -E ' s [0-9]+ KB' $OUT/$1.log) | $(grep '^decisions' $OUT/$1.log | grep -o '| all [0-9]*')"
  $Q 1 2 --est 600 --value $VAL -- python3 $B/mask9q.py $OUT/$1.bin $2 $OUT/$1.mask9 >> $LOG 2>&1 || fail "mask9 $1"; }
store() { local name=$1; shift; $Q 1 4 --est 300 --value $VAL -- python3 $B/unionm9b.py $OUT/$name.mask9 "$@" >> $LOG 2>&1 || fail "union $name"
  local n=$(( $(stat -c %s $OUT/$name.mask9) / 9 )); local ram=$(( n * 40 / 1000000000 + 2 )); [ $ram -lt 7 ] && [ $n -gt 50000000 ] && ram=7
  $Q 1 $ram --est 300 --value 61 -- /usr/bin/time -f "%e s %M KB" $B/chainstore maskbuild $OUT/$name.cs $OUT/$name.mask9 >> $LOG 2>&1 || fail "maskbuild $name"
  grep -q "mask store $OUT/$name.cs: $n boards.*first 1000 read back" $LOG || fail "maskbuild $name read back"
  cp $OUT/$name.cs $DEST/${PRE}_$name.cs || fail "copy $name"; log "store $DEST/${PRE}_$name.cs: $n boards, $(stat -c %s $DEST/${PRE}_$name.cs) bytes, md5 $(md5sum < $DEST/${PRE}_$name.cs | cut -c1-32)"; }
replay() { $Q 2 4 --est 2400 --value $VAL -- env OUTDIR=$OUT/msmiss bash $B/msmiss.sh $TABLE $DEST/${PRE}_$1.cs ${PRE}_$1 $HOLD $NHOLD > $OUT/msmiss_$1.txt 2>&1; echo "exit $?" >> $OUT/msmiss_$1.txt; }
clos $C_SAMPLE $C_FLOOR 5000 C $ENTRY 3 & clos $D_SAMPLE $D_FLOOR 3000 D $ENTRY 2 & clos $E_SAMPLE $E_FLOOR 14000 E $ENTRY_E 4 & wait
m9 C $C_FLOOR; m9 D $D_FLOOR; rm -f $OUT/C.bin $OUT/D.bin
store CD $OUT/C.mask9 $OUT/D.mask9
replay CD & R1=$!
m9 E $E_FLOOR
store CDE $OUT/CD.mask9 $OUT/E.mask9
replay CDE & wait
for k in CD CDE; do grep -q "^exit 0" $OUT/msmiss_$k.txt || fail "replay $k: $(tail -2 $OUT/msmiss_$k.txt | tr '\n' ' ')"; log "$(grep '^msmiss' $OUT/msmiss_$k.txt)"; done
sz() { echo "$(( $(stat -c %s $OUT/$1.mask9) / 9 )) boards, $(( $(stat -c %s $DEST/${PRE}_$1.cs) / 1000000 )) MB"; }
ms() { grep '^msmiss' $OUT/msmiss_$1.txt | sed 's/^msmiss [^:]*: //'; }
echo "- $(date +%H:%M) data agent: ${PRE} mask stores built by u8xstore2.sh (u8m_CD recipe on $TABLE, sqX and sq8y asked first): ${PRE}_CD.cs (cuts C + D, the recipe's 5,567 arrivals) $(sz CD); ${PRE}_CDE.cs (plus cut E from 9 in 10 of Lean's 53,427 arrivals at the same depth per arrival) $(sz CDE); cut E alone $(( $(stat -c %s $OUT/E.mask9) / 9 )) boards. Both in $DEST. Log $LOG." >> $JOURNAL
echo "- $(date +%H:%M) data agent: MSMISS replay of the two ${PRE} stores on the held-out arrivals at 31744 (1 in 10 of Lean's real arrivals, stack6 with $(basename $TABLE) at table 2, luck_v43b, seed 1127). ${PRE}_CD: $(ms CD). ${PRE}_CDE: $(ms CDE)." >> $JOURNAL
rm -f $OUT/C.mask9 $OUT/D.mask9; touch $OUT/done; log "done (E.bin and E.mask9 kept for a cut at another depth)"
exit 0
