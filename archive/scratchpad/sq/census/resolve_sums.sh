#!/bin/bash
# resolve_sums.sh NAME TAG BANDS G ARGS...: re-solve a live table on its own list with list exits worth the measured value of their
# tile-sum band (blkud --exitval sums:BANDS, lines "LO HI V"), then the gates before play: the 72 slot-drop boards and the lost7
# boards (advise), the set changes by kind (cmpmask, with the disjoint boards), and the live win of games visiting the disjoint boards
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/census; T=/mnt/steamlibrary/g2048math/tgt_lean/release; M=/mnt/steamlibrary/g2048math/blk
n=$1; tag=$2; bands=$3; g=$4; shift 4; ROOT=${XROOT:-/mnt/steamlibrary/g2048math/lean_exits}; [ "$n" = uni6x ] && ROOT=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/lean_exits; O=$ROOT/${n}_s$tag; mkdir -p $O
echo "== $n exits worth their band value ($bands)"; cat $bands
GB=${GB:-/mnt/steamlibrary/g2048math/techA/win16/sq_gate_boards.txt}; PR=""
if grep -q "^[0-9a-f]* [^ ]* [0-9]* $n " $GB; then python3 -c "import sys,struct; b=[int(l.split()[0],16) for l in open(sys.argv[1]) if not l.startswith('#') and l.split()[3]==sys.argv[2]]; open(sys.argv[3],'wb').write(b''.join(struct.pack('<Q',x) for x in b))" $GB $n $S/gateb_$n.u64; [ -n "$XP" ] && cat $XP >> $S/gateb_$n.u64; PR="--probe $S/gateb_$n.u64 $S/gatep_${n}_s$tag.txt"; fi
/usr/bin/time -f "%e s %M KB" $T/blkud $g $M/$n/arr.bin --arrin $M/$n/arr.bin "$@" --u16 --outv 0 --exitval ${EXM:-sums}:$bands --eps 0.0002 --maskout $O $PR 2>&1 | grep -E "^G = |^exit values|^exitpipe|rror|panic| s [0-9]+ KB|states solved|wrote"
du -sh $O
if [ "$n" = uni6x ]; then
echo "== the 72 boards"; $T/exitvis advise $M/$n $O $M/uni8q -- $(cat $S/ev72.hex) > $S/ev72_${n}_s$tag.txt
python3 - $S/ev72_${n}_s$tag.txt <<'PY'
import sys
L=[l.split("|") for l in open(sys.argv[1])]
def mv(x): return x.split(":")[1].strip()
def has(s,c): return s=="all" or all(ch in s for ch in c)
v=[(mv(a),mv(b),mv(c)) for _,a,b,c in L]
print(f"72 boards: new set equals live on {sum(a==b for a,b,c in v)}; contains uni8q's move: live {sum(has(a,c) for a,b,c in v if c not in ('-','all'))}, new {sum(has(b,c) for a,b,c in v if c not in ('-','all'))}; disjoint from live {sum(1 for a,b,c in v if a not in ('-','all') and b not in ('-','all') and not set(a)&set(b))}")
PY
echo "== lost7 boards"; $T/exitvis advise $M/$n $O $M/uni8q -- $(awk '{print $1}' /mnt/steamlibrary/g2048math/techA/arr32k/lost7_boards.txt)
fi
if [ -n "$PR" ]; then echo "== tech A's gate boards: allowed sets (live, new) and the new table's move values"; $T/exitvis advise $M/$n $O -- $(grep -v "^#" $GB | awk -v t=$n '$4==t {print $1}'); python3 $S/gate.py $GB $n $S/gatep_${n}_s$tag.txt; fi
echo "== set changes"; $T/exitvis cmpmask $M/$n $O $S/exitadj_$n.bin 12000 $S/disjoint_${n}_s$tag.bin $S/admit_${n}_s$tag.bin
TR=/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000; $T/exitvis bdconv $S/disjoint_${n}_s$tag.bin -- ${TR}_1.tr ${TR}_2.tr ${TR}_3.tr
echo "== live win of games visiting the boards where the new set admits an exit"; python3 -c "import sys; d=open(sys.argv[1],'rb').read(); open(sys.argv[2],'wb').write(b''.join(d[i:i+12] for i in range(0,len(d),16)))" $S/admit_${n}_s$tag.bin $S/admit12_${n}_s$tag.bin; $T/exitvis bdconv $S/admit12_${n}_s$tag.bin -- ${TR}_1.tr ${TR}_2.tr ${TR}_3.tr
echo "$n s$tag $(date +%H:%M)" > $S/resolve_${n}_s$tag.done
