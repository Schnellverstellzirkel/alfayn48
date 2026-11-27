#!/bin/bash
# runs/speed_check_sched.sh RAILS_OLD RAILS_NEW LTAB5 [GAMES]: the schedule of the look-ahead (rails --carries, runs/speed_apply_sched.py;
# speed agent, 2026-11-19). LTAB5: a table of five shapes with four stages (--lshapes lines,squares,L,T,S --lstages 11,12,13).
# 1 without --carries the output is the one of RAILS_OLD; 2 a schedule that changes nothing gives the plain output (every
# board near a carry, by --near 0.5 or --nearlo 1; the middle setting equal to the command line's); 3 a schedule with every board in the middle gives
# the output of the middle setting run plainly; 4 a real schedule: 1 and 4 threads give the same output, it differs from
# both plain settings and both kinds of moves are counted; 5 with --lhand the hand-set part does not follow the schedule;
# 6 the third setting (--hiahead K --hipcut P: the last share before a carry). NOHI=1 skips part 6 (a reader without it).
# 7 --pcuttight E (a board with at most E empty cells is never cut by its probability) and --tightahead N [--tightat E]
# (N more tiles ahead when the board to move has at most E empty cells); 8 --hitight E (--pcuttight E in the last share
# of a band only); NOTIGHT=1 skips parts 7 and 8.
O=$1; R=$2; L5=$3; G=${4:-6}; T=$(mktemp -d); bad=0
same() { if cmp -s $T/$1 $T/$2 && [ -s $T/$1 ]; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
differ() { if cmp -s $T/$1 $T/$2; then echo "DIFF   $3 (the outputs are equal)"; bad=1; else echo "same   $3"; fi; }
A="--v 31 --ltab $L5 --lshapes lines,squares,L,T,S --lstages 11,12,13"
run() { th=$1; bin=$2; out=$3; shift 3; RAYON_NUM_THREADS=$th $bin "$@" 2> $T/$out.err > $T/$out; }
run 4 $O a $G 9 $A --ahead 5 --pcut 1e-2; run 4 $R b $G 9 $A --ahead 5 --pcut 1e-2; same a b "1 no --carries, --ahead 5 --pcut 1e-2: old and new"
run 4 $O c $G 9 $A --ahead 3 --no4 2; run 4 $R d $G 9 $A --ahead 3 --no4 2; same c d "1 no --carries, --ahead 3 --no4 2: old and new"
run 4 $O e $G 9 $A --ahead 3 --pcut 3e-2; run 4 $R f $G 9 $A --ahead 3 --pcut 3e-2; same e f "1 no --carries, --ahead 3 --pcut 3e-2: old and new"
run 4 $R g $G 9 $A --ahead 5 --pcut 1e-2 --carries 0,100000 --near 0.5 --midahead 3 --midpcut 3e-2; same a g "2 every board near a carry = the plain run"
run 4 $R h $G 9 $A --ahead 5 --pcut 1e-2 --carries 0,2048,4096,8192,16384 --midahead 5 --midpcut 1e-2; same a h "2 the middle setting equal to the command line's = the plain run"
run 4 $R i $G 9 $A --ahead 5 --pcut 1e-2 --carries 0,10000000 --near 0 --midahead 3 --midpcut 3e-2; same e i "3 every board in the middle = the plain run of the middle setting"
run 4 $R j $G 9 $A --ahead 5 --pcut 1e-2 --carries 0,2048,4096,8192,16384 --near 0.25 --midahead 3 --midpcut 3e-2; run 1 $R k $G 9 $A --ahead 5 --pcut 1e-2 --carries 0,2048,4096,8192,16384 --near 0.25 --midahead 3 --midpcut 3e-2
same j k "4 a real schedule: 1 and 4 threads"; differ j a "4 the schedule differs from the plain deep run"; differ j e "4 the schedule differs from the plain cheap run"
grep -a "^sched" $T/j.err | cut -c1-200; if grep -aq "^sched | [1-9][0-9]* moves in the middle.*, [1-9][0-9]* near" $T/j.err; then echo "same   4 both kinds of moves are counted"; else echo "DIFF   4 the count of the schedule"; bad=1; fi
run 4 $R n $G 9 $A --ahead 5 --pcut 1e-2 --carries 0,2048,4096,8192,16384 --nearlo 0.25 --nearhi 0.25 --midahead 3 --midpcut 3e-2; same j n "4 --nearlo 0.25 --nearhi 0.25 = --near 0.25"
run 4 $R o $G 9 $A --ahead 5 --pcut 1e-2 --carries 0,2048,4096,8192,16384 --nearlo 0 --nearhi 0.25 --midahead 3 --midpcut 3e-2; differ j o "4 --nearlo 0 --nearhi 0.25 differs from --near 0.25"
run 4 $R q $G 9 $A --ahead 5 --pcut 1e-2 --carries 0,10000000 --nearlo 1 --nearhi 0 --midahead 3 --midpcut 3e-2; same a q "2 --nearlo 1: every board near = the plain run"
if [ -z "$NOHI" ]; then C4="--carries 0,2048,4096,8192,16384"
run 4 $R r $G 9 $A --ahead 5 --pcut 1e-2 $C4 --near 0.25 --midahead 3 --midpcut 3e-2 --hiahead 5 --hipcut 1e-2; same j r "6 --hiahead and --hipcut equal to the command line's = the schedule without them"
run 4 $R s $G 9 $A --ahead 5 --pcut 1e-2 $C4 --nearlo 0.25 --nearhi 0 --midahead 3 --midpcut 3e-2; run 4 $R u $G 9 $A --ahead 5 --pcut 1e-2 $C4 --near 0.25 --midahead 3 --midpcut 3e-2 --hiahead 3 --hipcut 3e-2; same s u "6 --hiahead and --hipcut equal to the middle setting = the middle up to the carry (--nearhi 0)"
run 4 $R w $G 9 $A --ahead 5 --pcut 1e-2 $C4 --near 0.25 --midahead 3 --midpcut 3e-2 --hiahead 4 --hipcut 1e-2; run 1 $R y $G 9 $A --ahead 5 --pcut 1e-2 $C4 --near 0.25 --midahead 3 --midpcut 3e-2 --hiahead 4 --hipcut 1e-2
same w y "6 three settings: 1 and 4 threads"; differ w j "6 three settings differ from two"; grep -a "^sched" $T/w.err | cut -c1-220
fi
if [ -z "$NOTIGHT" ]; then
run 4 $R ta $G 9 $A --ahead 3 --pcut 1e-9; run 4 $R tb $G 9 $A --ahead 3 --pcut 1e-9 --pcuttight 2; same ta tb "7 --pcuttight changes nothing when nothing is cut (--pcut 1e-9)"
run 4 $R tc $G 9 $A --ahead 3 --pcut 3e-2 --pcuttight 16; same ta tc "7 --pcuttight 16 (every board tight) = the look-ahead without a cut"
run 4 $R td $G 9 $A --ahead 4 --pcut 3e-2 --pcuttight 1; run 1 $R te $G 9 $A --ahead 4 --pcut 3e-2 --pcuttight 1; same td te "7 --pcuttight 1: 1 and 4 threads"
run 4 $R tf $G 9 $A --ahead 4 --pcut 3e-2; differ td tf "7 --pcuttight 1 differs from the plain cut"
run 4 $R tg $G 9 $A --ahead 3 --pcut 3e-2 --tightahead 0; run 4 $R th $G 9 $A --ahead 3 --pcut 3e-2; same tg th "7 --tightahead 0 = the plain run"
run 4 $R ti $G 9 $A --ahead 3 --pcut 3e-2 --tightahead 1 --tightat 16; run 4 $R tj $G 9 $A --ahead 4 --pcut 3e-2; same ti tj "7 --tightahead 1 on every board (--tightat 16) = one more tile ahead"
run 4 $R tk $G 9 $A --ahead 4 --pcut 3e-2 --carries 0,10000000 --nearlo 0 --nearhi 1 --midahead 4 --midpcut 3e-2 --hitight 1; same td tk "8 --hitight 1 with the whole band as last share = --pcuttight 1"
run 4 $R tl $G 9 $A --ahead 4 --pcut 3e-2 --carries 0,2048,4096,8192,16384 --nearlo 0 --nearhi 0.25 --midahead 4 --midpcut 3e-2 --hitight 1; run 1 $R tm $G 9 $A --ahead 4 --pcut 3e-2 --carries 0,2048,4096,8192,16384 --nearlo 0 --nearhi 0.25 --midahead 4 --midpcut 3e-2 --hitight 1
same tl tm "8 --hitight 1 in the last quarter: 1 and 4 threads"; differ tl tf "8 --hitight 1 in the last quarter differs from the plain cut"; differ tl td "8 --hitight 1 in the last quarter differs from --pcuttight 1"
fi
run 4 $O l $G 9 $A --ahead 5 --pcut 1e-2 --lhand 13; run 4 $R m $G 9 $A --ahead 5 --pcut 1e-2 --lhand 13 --carries 20000,10000000 --near 0 --midahead 3 --midpcut 3e-2; same l m "5 --lhand 13 with a schedule from tile sum 20000 on (only the hand-set part plays there): it keeps its setting"
grep -a "^sched" $T/m.err | cut -c1-200
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
