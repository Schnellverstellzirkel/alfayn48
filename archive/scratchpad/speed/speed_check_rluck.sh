#!/bin/bash
# runs/speed_check_rluck.sh OLD NEW LTAB5 [GAMES]: rails before and after runs/speed_apply_rluck.py (speed agent, 2026-11-18).
# LTAB5: a table of five shapes with four stages (--lshapes lines,squares,L,T,S --lstages 11,12,13).
# 1. Without the new options the two binaries write the same bytes (version 30, five shapes, with --pcut and --lhand).
# 2. With --gamelist (and --gluck2) the output of rails is the same bytes as without, and the list is the same file with
#    1 and 4 threads. Its column Z counts the games that the output of rails counts as reaching the tile.
# 3. The lucks have mean zero: over 3,000 games of version 30 one tile ahead, the mean of each luck sum is within 4
#    standard errors of 0.
# 4. --stopat 9 --arrivals: as many boards as lines with Z = 1, each with a tile of 512 or more; then --pool --poolrep 3
#    plays 3 games per board (the list has 3 lines per board) and the same bytes with 1 and 4 threads.
OLD=$1; NEW=$2; L5=$3; G=${4:-6}; T=$(mktemp -d); bad=0
same() { if cmp -s $T/$1 $T/$2 && [ -s $T/$1 ]; then echo "same   $3"; else echo "DIFF   $3"; bad=1; fi; }
R5="--v 31 --ltab $L5 --lshapes lines,squares,L,T,S --lstages 11,12,13"
run() { th=$1; out=$2; bin=$3; shift 3; RAYON_NUM_THREADS=$th $bin "$@" 2> /dev/null > $T/$out; }
k=0
for A in "--v 30 --ahead 2" "--v 30 --ahead 5 --pcut 1e-2" "$R5 --ahead 3 --no4 2" "$R5 --ahead 5 --pcut 1e-2 --lhand 12"; do k=$((k + 1))
  run 4 a $OLD $G 9 $A; run 4 b $NEW $G 9 $A; same a b "1.$k before and after, no new option: $A"
  run 4 c $NEW $G 9 $A --gamelist $T/l4 --gluck2; same b c "2.$k the output with --gamelist --gluck2 = without: $A"
  run 1 d $NEW $G 9 $A --gamelist $T/l1 --gluck2; same l1 l4 "2.$k the list with 1 and 4 threads: $A"
done
run 4 e $NEW 3000 5 --v 30 --ahead 1 --gamelist $T/lz --gluck2 --lwin 11
python3 - $T/lz $T/e <<'PY' || bad=1
import sys, re, numpy as np
D = np.loadtxt(sys.argv[1]); n = len(D); L = D[:, 4:68].sum(1); R = D[:, 68:132].sum(1); ok = True
for name, x in (("luck", L), ("second luck", R)):
    z = x.mean() / (x.std(ddof=1) / np.sqrt(n)); good = abs(z) < 4 and x.std() > 0; ok &= good
    print(f"{'same  ' if good else 'DIFF  '} 3 {name}: mean {x.mean():+.2f} +- {x.std(ddof=1) / np.sqrt(n):.2f} over {n} games ({z:+.2f} standard errors from 0)")
m = re.search(r"reach\s+2048:\s+([\d.]+)%", open(sys.argv[2]).read()); share = 100 * D[:, 0].mean(); good = m is not None and abs(float(m.group(1)) - share) < 0.006; ok &= good
print(f"{'same  ' if good else 'DIFF  '} 2 the column Z of the list ({share:.2f}%) = the share of rails for the 2048 ({m.group(1) if m else '?'}%)")
sys.exit(0 if ok else 1)
PY
run 4 f $NEW 40 7 --v 30 --ahead 1 --stopat 9 --arrivals $T/arr --gamelist $T/la
na=$(awk '$1 == 1' $T/la | wc -l); nbd=$(( $(stat -c %s $T/arr) / 8 ))
okb=$(python3 -c "import numpy as np; b = np.fromfile('$T/arr', dtype=np.uint64); print(int(all(max((int(x) >> (4 * i)) & 15 for i in range(16)) >= 9 for x in b)))")
if [ "$na" = "$nbd" ] && [ "$na" -gt 0 ] && [ "$okb" = 1 ]; then echo "same   4 --stopat 9: $na games arrived, $nbd boards written, each with a 512 or more"; else echo "DIFF   4 --stopat: $na lines with Z = 1, $nbd boards"; bad=1; fi
run 4 g $NEW $((3 * nbd)) 8 --v 30 --ahead 1 --pool $T/arr --poolrep 3 --gamelist $T/lb4; run 1 h $NEW $((3 * nbd)) 8 --v 30 --ahead 1 --pool $T/arr --poolrep 3 --gamelist $T/lb1
same g h "4 --pool --poolrep 3: the output with 1 and 4 threads"; same lb1 lb4 "4 --pool --poolrep 3: the list with 1 and 4 threads"
[ "$(wc -l < $T/lb4)" = "$((3 * nbd))" ] && echo "same   4 the list of stage B has 3 lines per arrival board" || { echo "DIFF   4 lines of the list of stage B"; bad=1; }
rm -rf "$T"; [ $bad = 0 ] && echo "ALL SAME" || echo "DIFFERENT"
