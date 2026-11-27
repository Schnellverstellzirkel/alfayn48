#!/bin/bash
# msmiss.sh TABLE STORE NAME ENTRIES [N] (data agent 2026-11-27 16:19): the MSMISS replay of one mask store. stack6 (runs/player_stack6.conf)
# with TABLE in uni8q's place (bin/player_stack6.frozen.conf, the copy of 16:29) (table 2, after sqX and sq8y) and STORE answering in its place; G2048_MSMISS=1 prints "msplay TABLE GAME MOVE
# SUM BOARD MASK INSET" at each store miss where the table would advise. Plays the boards of ENTRIES (u64, arrivals at 31744) to the end,
# seed 1127, luck_v43b on the CPU path (as Lean's clean pair). Writes OUTDIR/NAME.conf, .out, .log and prints one summary line.
W=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u8xstore
M=/mnt/steamlibrary/g2048math; TABLE=$1; STORE=$2; NAME=$3; ENT=$4; N=${5:-$(( $(stat -c %s $ENT) / 8 ))}; O=${OUTDIR:-$W/msmiss}; mkdir -p $O
cd /home/amipo/workspace/Glass-of-water/g2048
grep -vF -e 'player_u8cd.conf: UMASK[2] is $(basename' -e 'export G2048_MSTORE=' $W/bin/player_stack6.frozen.conf | sed "s#^  \"\$M/blk/uni8q\"#  \"$TABLE\"#" > $O/$NAME.conf
[ "$(diff $W/bin/player_stack6.frozen.conf $O/$NAME.conf | grep -c '^<')" -ge 2 ] || { echo "msmiss: conf is not stack6 minus the store lines"; exit 3; }
grep -qF "  \"$TABLE\"" $O/$NAME.conf || { echo "msmiss: $TABLE is not in the conf"; exit 3; }
echo "[ \"\$(basename \"\${UMASK[2]}\")\" = \"$(basename $TABLE)\" ] || { echo \"msmiss conf: UMASK[2] is \${UMASK[2]}\"; exit 5; }" >> $O/$NAME.conf
echo "export G2048_MSTORE=$STORE:2 G2048_MSMISS=1" >> $O/$NAME.conf
env -u G2048_GPUW -u G2048_GPUCHUNK -u G2048_GPUWAIT PLAYER_FLIGHT=0 PLAYER_CONF=$O/$NAME.conf PLAYER_BIN=$M/bin/luck_v43b bash runs/player.sh $N 1127 $O/$NAME.out $ENT > $O/$NAME.play 2>&1
[ "$(wc -l < $O/$NAME.out 2>/dev/null)" = "$N" ] || { echo "msmiss $NAME FAILED: $(tail -2 $O/$NAME.play | tr '\n' ' ')"; exit 4; }
grep -q "G2048_MSTORE $STORE" $O/$NAME.log || { echo "msmiss $NAME FAILED: the store line is not in the log"; exit 4; }
python3 - $O/$NAME.log $O/$NAME.out $NAME $N <<'PY'
import sys, collections
log, out, name, n = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
ms = [l.split() for l in open(log) if l.startswith('msplay 2 ')]; g = collections.Counter(int(p[2]) for p in ms); s = [int(p[4]) for p in ms]
band = lambda lo, hi: sum(1 for x in s if lo <= x < hi); ins = sum(1 for p in ms if p[-1] == '1'); won = sum(1 for l in open(out) if l.startswith('1'))
print(f"msmiss {name}: {n} games, won {won} ({100 * won / n:.2f}%), store misses where the table advises {len(ms)} ({len(ms) / n:.4f} a game) in {len(g)} games ({100 * len(g) / n:.2f}%); "
      f"at 31744-31759 {band(31744, 31760)}, 31760-32255 {band(31760, 32256)}, 32256-32639 {band(32256, 32640)}, 32640 and up {band(32640, 10 ** 9)}; played move inside the table's set on {ins} of them")
PY
grep -h "G2048_MSTORE\|--umask 2" $O/$NAME.log | cut -c1-200
