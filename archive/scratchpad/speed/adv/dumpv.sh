#!/bin/bash
# architecture agent 2026-11-25: the 96 differing sets with the store's move values (luck_cs7, e_u16 + fringe, check mode, 1,000 games, seed 73)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; P=$M/pools/our32512.bin
G2048_CHAINSTORE=$A/e_u16.cs:1 G2048_CSFRINGE=$A/f_u16.cs G2048_CSMASK=1 G2048_CSCHECK=1 G2048_CSDUMP=1 PLAYER_BIN=$A/luck_cs7 runs/player.sh 1000 73 $A/dv.txt $P | tail -1
cmp $A/rc_off.txt $A/dv.txt && echo "same bytes as flag off"
python3 - $A/dv.log <<'PY'
import sys, re
rows = []
for l in open(sys.argv[1]):
    if not l.startswith("csmdump"): continue
    m = re.search(r"k (\d) store (.*) uni8q (.*) v \[(.*)\] fw \[(.*)\]$", l)
    if not m or m.group(1) != "1": continue
    s = [x == "true" for x in re.findall(r"true|false", m.group(2))]; u = [x == "true" for x in re.findall(r"true|false", m.group(3))]
    v = [float(x) for x in m.group(4).split(",")]; f = [float(x) for x in m.group(5).split(",")]; best = max(0.0, max(v))
    for d in range(4):
        if u[d] and not s[d]: rows.append((best - v[d], f[d], best, l.split()[3], d))
rows.sort(); print(len(rows), "moves uni8q allows and the store drops")
import collections
print("margin best - v (eps 2e-4): under 3e-4:", sum(r[0] < 3e-4 for r in rows), "| 3e-4 to 1e-3:", sum(3e-4 <= r[0] < 1e-3 for r in rows), "| 1e-3 to 1e-2:", sum(1e-3 <= r[0] < 1e-2 for r in rows), "| over 1e-2:", sum(r[0] >= 1e-2 for r in rows))
print("found weight of the dropped move under 1:", sum(r[1] < 1 - 1e-9 for r in rows), "| best value 1.0:", sum(r[2] >= 1.0 - 1e-9 for r in rows))
for r in rows[:4] + rows[-6:]: print("  margin %.6f fw %.4f best %.6f board %s move %d" % r)
PY
echo "dumpv end $(date +%H:%M)"
