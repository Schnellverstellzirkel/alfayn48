#!/bin/bash
# architecture agent 2026-11-26 22:05: blpi5.sh [FIRST LAST]: blpi.sh under the stack5 player (runs/player_stack5bl.conf, luck_v42: u8m_CD at table 1, ENVUM,
# dvwin, free12 store, all exported by the conf, so the unset below cannot remove them), G2048_BLIST=${BL:-1}:live (default table 1, u8m_CD/uni8q:
# MASK and INSET are uni8q's own table, the move, SRC and TABLE are play's). Pools PIDIR (default w32pi)/poolBATCH_NNN.bin, out blistBATCH_NNN.txt, lines
# "blist GAME BOARD MOVE MASK INSET SRC TABLE" (MASK, INSET: uni8q's own table, not the store). Beside each, blistBATCH_NNN.miss: "msmiss BOARD
# MASK INSET" for every board where u8m_CD does not hold the board and uni8q advises (G2048_MSMISS=1, prints only). MOVE 9 boards are played again at FLIGHT 32 (runs/player_stack5bl_f32.conf), up to 3 rounds.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; D=$S/opt3/${PIDIR:-w32pi}; W=$A/pi5
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_MSCHECK G2048_MSMISS; mkdir -p $W
for i in $(seq -f %03g ${1:-0} ${2:-23}); do P=$D/pool${BATCH:-0}_$i.bin; O=$D/blist${BATCH:-0}_$i.txt; [ -f $P ] || continue; [ -s $O ] && continue
  n=$(( $(stat -c %s $P) / 8 )); t0=$(date +%s); ln -sf /dev/null $W/b$i.out
  G2048_MSMISS=1 PLAYER_CONF=runs/player_stack5bl.conf G2048_BLIST=${BL:-1}:live runs/player.sh $n 20261125 $W/b$i.out $P > /dev/null 2>&1; t1=$(date +%s)
  grep -o "blist [0-9]* [0-9a-f]\{16\} [0-9] [0-9]* [01] [0-9]* [0-9]*" $W/b$i.log > $W/b$i.txt; m0=$(wc -l < $W/b$i.txt)
  grep -o "msplay 1 [0-9]* 0 [0-9]* [0-9a-f]\{16\} [0-9]* [01]" $W/b$i.log | awk '{print "msmiss", $6, $7, $8}' > $W/m$i.txt
  [ $m0 -gt $(( n * 9 / 10 )) ] || { echo "blpi: pool${BATCH:-0}_$i FAILED ($m0 lines of $n)"; tail -3 $W/b$i.log; exit 3; }
  for round in 1 2 3; do
    python3 - $W/b$i.txt $W/r$i.bin <<'PY' || break
import sys, struct; sys.path.insert(0, "/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv"); from trmv import mv
R = [b for b in (l.split()[2] for l in open(sys.argv[1]) if l.split()[3] == "9") if any(mv(int(b, 16), d) != int(b, 16) for d in range(4))]   # dead boards are not retried
open(sys.argv[2], "wb").write(b"".join(struct.pack("<Q", int(b, 16)) for b in R)); sys.exit(0 if R else 1)
PY
    m=$(( $(stat -c %s $W/r$i.bin) / 8 )); ln -sf /dev/null $W/r$i.out
    G2048_MSMISS=1 PLAYER_CONF=runs/player_stack5bl_f32.conf G2048_BLIST=${BL:-1}:live runs/player.sh $m 20261125 $W/r$i.out $W/r$i.bin > /dev/null 2>&1
    grep -o "msplay 1 [0-9]* 0 [0-9]* [0-9a-f]\{16\} [0-9]* [01]" $W/r$i.log | awk '{print "msmiss", $6, $7, $8}' >> $W/m$i.txt
    python3 - $W/b$i.txt $W/r$i.log <<'PY'
import sys; L = [l.split() for l in open(sys.argv[1])]; import re; R = {x[2]: x for x in (m.split() for m in re.findall(r"blist \d+ [0-9a-f]{16} \d \d+ [01] \d+ \d+", open(sys.argv[2]).read())) if x[3] != "9"}   # stderr can split a line
out = [(l[:2] + R[l[2]][2:] if l[3] == "9" and l[2] in R else l) for l in L]
open(sys.argv[1], "w").write("".join(" ".join(l) + "\n" for l in out)); print(f"blpi:   retry: {len(R)} boards answered, {sum(l[3] == '9' for l in out)} still without a move")
PY
  done
  sort -u $W/m$i.txt > ${O%.txt}.miss.part && mv ${O%.txt}.miss.part ${O%.txt}.miss
  sort -k2,2n $W/b$i.txt > $O.part && mv $O.part $O
  echo "blpi: pool${BATCH:-0}_$i, $n boards in $((t1 - t0)) s ($(date +%H:%M)): $(wc -l < $O) lines, $(awk '$4==9' $O | wc -l) with MOVE 9 (dead boards and unanswered), $((n - $(wc -l < $O))) boards with no line (dead) | $(grep -h 'luck | memory' $W/b$i.log | cut -c15-60)"
  rm -f "${W:?}/b$i.txt" "${W:?}/m$i.txt" "${W:?}/b$i.log" "${W:?}/r$i.bin" "${W:?}/r$i.log" "${W:?}/b$i.out" "${W:?}/r$i.out"
done; echo "blpi end $(date +%H:%M)"
