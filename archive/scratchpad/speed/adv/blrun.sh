#!/bin/bash
# architecture agent 2026-11-25: blrun.sh POOL NAME: the live conf's move on every board of POOL with uni6x (table 3) off (G2048_BLIST=3,
# luck_v33c), one game a board; boards the search left without a move (MOVE 9) are played again in pools of 32, up to 3 rounds.
# Lines (blist GAME BOARD MOVE MASK INSET SRC TABLE) to bl_NAME.txt, GAME = the index in POOL
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN G2048_MSTORE G2048_MSCHECK G2048_MSMISS
P=$1; name=$2; n=$(( $(stat -c %s $P) / 8 )); t0=$(date +%s)
G2048_BLIST=3 PLAYER_BIN=$A/luck_v33c runs/player.sh $n 20261125 $A/bl_$name.out $P > /dev/null || { echo "blrun $name FAILED"; tail -3 $A/bl_$name.log; exit 3; }
t1=$(date +%s); grep '^blist' $A/bl_$name.log > $A/bl_$name.txt; rm -f "${A:?}/bl_$name.out"
echo "blrun $name: $n boards, $(( t1 - t0 )) s, $(wc -l < $A/bl_$name.txt) lines, $(awk '$4==9' $A/bl_$name.txt | wc -l) without a move | $(grep -h 'luck | memory' $A/bl_$name.log | cut -c15-70)"
for round in 1 2 3; do
  python3 - $A/bl_$name.txt $A/bl_${name}_r.bin <<'PY' || break
import sys, struct; L = [l.split() for l in open(sys.argv[1])]; R = [l for l in L if l[3] == "9"]
open(sys.argv[2], "wb").write(b"".join(struct.pack("<Q", int(l[2], 16)) for l in R)); sys.exit(0 if R else 1)
PY
  m=$(( $(stat -c %s $A/bl_${name}_r.bin) / 8 )); : > $A/bl_${name}_r.txt
  for ((k = 0; k < m; k += 32)); do c=$(( m - k < 32 ? m - k : 32 ))
    G2048_BLIST=3 PLAYER_BIN=$A/luck_v33c runs/player.sh $c 20261125 $A/bl_${name}_r.out $A/bl_${name}_r.bin --first $k > /dev/null; grep '^blist' $A/bl_${name}_r.log >> $A/bl_${name}_r.txt; done
  python3 - $A/bl_$name.txt $A/bl_${name}_r.txt <<'PY'
import sys; L = [l.split() for l in open(sys.argv[1])]; R = {l[2]: l for l in (x.split() for x in open(sys.argv[2])) if l[3] != "9"}
out = [(R[l[2]][:1] + l[1:2] + R[l[2]][2:] if l[3] == "9" and l[2] in R else l) for l in L]
open(sys.argv[1], "w").write("".join(" ".join(l) + "\n" for l in out)); print(f"  round: {len(R)} boards answered again, {sum(l[3] == '9' for l in out)} still without a move")
PY
done
rm -f "${A:?}/bl_${name}_r.out" "${A:?}/bl_${name}_r.bin"
python3 - $A/bl_$name.txt $n $(( t1 - t0 )) <<'PY'
import sys, collections; L = [l.split() for l in open(sys.argv[1])]; n, w = int(sys.argv[2]), int(sys.argv[3])
C = collections.Counter(); S = collections.Counter()
for l in L:   # blist GAME BOARD MOVE MASK INSET SRC TABLE
    if l[3] == "9": C["no move"] += 1
    elif l[6] in ("1", "2", "3") and l[7] in ("0", "1", "2"): C["shadowed"] += 1
    elif l[4] == "0": C["uni6x no advice"] += 1
    else: C["decides"] += 1; C["residual"] += l[5] == "0"; S[l[6]] += 1
d = C["decides"]
print(f"blrun summary: {len(L)} of {n} boards; shadowed by tables 0 to 2: {C['shadowed']}; uni6x without advice: {C['uni6x no advice']}; uni6x decides: {d}, "
      f"the live move outside uni6x's set (residual): {C['residual']} = {100 * C['residual'] / max(1, d):.2f}% of those ({100 * C['residual'] / max(1, n):.2f}% of all boards); "
      f"no move after the retries: {C['no move']}; {1e3 * w / max(1, n):.3f} ms a board in the main run; sources {dict(S)}")
PY
