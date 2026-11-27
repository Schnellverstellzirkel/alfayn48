#!/bin/bash
# bl5chk_cpu.sh (architecture agent 2026-11-27 01:40, coordinator): the same check on the CPU path (PLAYER_FLIGHT=0: --fold, no --gpuflight), into bl5chk_cpu/.
# architecture agent 2026-11-26 22:12 (coordinator 21:40): byte check of the BLIST conf after 31744. bl5chk/pool.bin holds 2,092 distinct boards of
# tile sum 31744 and more from the stack5 byte-check games (stk5chk/arm.src, luck_v40): all 1,166 envelope moves, all 216 ENVUM vetoes, and up to
# 80 of every other (code, table) source. Each is played once under runs/player_stack5bl.conf with G2048_BLIST=1:live (luck_v42); the blist
# MOVE, SRC and TABLE must equal the move, srclog code and table of stack5's own play (bl5chk/expect.txt). Pass: 0 differ (MOVE 9 counted apart).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; D=$A/bl5chk_cpu
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_MSCHECK G2048_MSMISS
n=$(( $(stat -c %s $D/pool.bin) / 8 )); ln -sf /dev/null $D/b.out
PLAYER_FLIGHT=0 G2048_MSMISS=1 PLAYER_CONF=runs/player_stack5bl.conf G2048_BLIST=1:live runs/player.sh $n 20261125 $D/b.out $D/pool.bin > $D/run.txt 2>&1
grep -o "blist [0-9]* [0-9a-f]\{16\} [0-9] [0-9]* [01] [0-9]* [0-9]*" $D/b.log > $D/blist.txt
python3 - $D/expect.txt $D/blist.txt <<'PY'
import sys, collections
E = {l.split()[0]: l.split()[1:] for l in open(sys.argv[1])}; B = {l.split()[2]: l.split() for l in open(sys.argv[2])}
c = collections.Counter(); bad = []
for b, (d, code, tab) in E.items():
    if b not in B: c["no line"] += 1; continue
    x = B[b]
    if x[3] == "9": c["MOVE 9"] += 1; continue
    k = ("move" if x[3] != d else "") + (" src" if x[6] != code else "") + (" table" if x[7] != tab else "")
    if k: c["differ:" + k] += 1; bad.append((b, d, code, tab, x[3], x[6], x[7]))
    else: c["equal"] += 1
print(f"bl5chk: {len(E)} boards: " + ", ".join(f"{k} {v}" for k, v in sorted(c.items())))
for x in bad[:12]: print("bl5chk: DIFF board %s stack5 move %s src %s table %s, blist move %s src %s table %s" % x)
PY
