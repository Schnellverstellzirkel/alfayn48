#!/bin/bash
# architecture agent 2026-11-27 02:00 (coordinator): when seeds 4 and 5 of stack5go have read, pool them (the clean pool, 8,000 pairs) the same way
# stack5go.sh will at its end, print the read, then queue f12rep3.sh at value 62 (coordinator: after the clean pool reads).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do unset $v; done
until grep -q "^pairtest stack5_empty_4: 4000 of 4000" $A/stack5_4.txt 2>/dev/null && grep -q "^pairtest stack5_empty_5: 4000 of 4000" $A/stack5_5.txt 2>/dev/null; do
  grep -qE "^pairretry: stack5_empty_[45] .*ended without" $A/stack5_4.txt $A/stack5_5.txt 2>/dev/null && ! pgrep -f "pairretry.sh stack5_empty_[45] " > /dev/null && { echo "clean45: a clean seed ended without a read ($(date +%H:%M))"; exit 3; }
  sleep 120; done
python3 - $M <<'PY'
import sys, re, subprocess
M = sys.argv[1]; C, T = [], []
for s in (4, 5):
    d = f"{M}/pairtest/stack5_empty_{s}"; cb = re.search(r"control (\S+)", open(d + "/result.txt").readline()).group(1)
    c = open(cb).read().splitlines()[:4000]; t = open(d + "/treat.out").read().splitlines(); assert len(c) == len(t) == 4000, (s, len(c), len(t)); C += c; T += t
fc, ft = f"{M}/pairtest/stack5_ctl_clean45.out", f"{M}/pairtest/stack5_treat_clean45.out"
open(fc, "w").write("\n".join(C) + "\n"); open(ft, "w").write("\n".join(T) + "\n")
r = subprocess.run(["python3", "runs/pairtest.py", "look", fc, ft, str(len(C)), "1", "1"], capture_output=True, text=True)
g = sum(1 for a, b in zip(C, T) if a.split()[0] != b.split()[0] and b.split()[0] == "1"); l = sum(1 for a, b in zip(C, T) if a.split()[0] != b.split()[0] and b.split()[0] != "1")
print(f"clean45: clean pool (8000 pairs, seeds 4 5): {r.stdout.strip()} | {g} gained, {l} lost")
PY
echo "clean45: queue f12rep3 at value 62 ($(date +%H:%M))"
runs/qrun.sh speed 1 6 --timed --gpu 900 --gshared f94:5800 --shared f94:6 --value 62 --est 3600 -- bash $A/f12rep3.sh > $A/f12rep3.txt 2>&1
echo "clean45: f12rep3 ended ($(date +%H:%M)): $(grep -E '^f12rep3' $A/f12rep3.txt | tail -3 | tr '\n' ' ' | cut -c1-400)"
