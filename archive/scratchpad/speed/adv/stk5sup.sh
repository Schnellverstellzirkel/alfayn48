#!/bin/bash
# architecture agent 2026-11-27 03:40 (coordinator 03:22/03:27): supervisor of the stack5 headline seeds. The running pairretry processes keep
# the old code (6 tries in all, card failures counted). When one of them ends without its seed's read, the seed is started again with the
# new pairretry.sh (card failures not counted, G2048_ALLOCWAIT 900), with stack5go's own arguments; it resumes at the first missing chunk.
# When all five seeds have read, the pools are read the way stack5go.sh reads them (its own pooling may run before a restarted seed ends).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do unset $v; done
declare -A V=([4]=67.05 [5]=67.04 [1]=67.03 [2]=67.02 [3]=67.01)
done_s() { grep -q "^pairtest stack5_empty_$1: 4000 of 4000" $A/stack5_$1.txt 2>/dev/null; }
while true; do
  n=0
  for s in 4 5 1 2 3; do
    if done_s $s; then n=$((n + 1)); continue; fi
    pgrep -f "pairretry.sh stack5_empty_$s " > /dev/null && continue
    mk=; [ $s -ge 4 ] && mk=--make-control
    echo "stk5sup: seed $s has no pairretry and no read, started again with the new pairretry.sh ($(date +%H:%M))"
    setsid nohup bash $A/pairretry.sh stack5_empty_$s runs/player_stack5.conf 4000 $s --looks 1 --name stack5_empty_$s $mk --ram 6 --gpu 900 --value ${V[$s]} --kind speed >> $A/stack5_$s.txt 2>&1 &
    sleep 20
  done
  [ $n -eq 5 ] && break
  sleep 120
done
echo "stk5sup: all five seeds have read ($(date +%H:%M))"
grep -h "^pairtest stack5_empty_[0-9]: 4000 of" $A/stack5_[12345].txt | cut -c1-250
python3 - $M <<'PY'
import sys, re, subprocess
M = sys.argv[1]; C, T = [], []
for s in (1, 2, 3, 4, 5):
    d = f"{M}/pairtest/stack5_empty_{s}"; cb = re.search(r"control (\S+)", open(d + "/result.txt").readline()).group(1)
    c = open(cb).read().splitlines()[:4000]; t = open(d + "/treat.out").read().splitlines(); assert len(c) == len(t) == 4000, (s, len(c), len(t)); C += c; T += t
def look(name, seeds):
    c = sum((C[4000 * (s - 1):4000 * s] for s in seeds), []); t = sum((T[4000 * (s - 1):4000 * s] for s in seeds), [])
    fc, ft = f"{M}/pairtest/stack5_ctl_{name}.out", f"{M}/pairtest/stack5_treat_{name}.out"
    open(fc, "w").write("\n".join(c) + "\n"); open(ft, "w").write("\n".join(t) + "\n")
    r = subprocess.run(["python3", "runs/pairtest.py", "look", fc, ft, str(len(c)), "1", "1"], capture_output=True, text=True)
    g = sum(1 for a, b in zip(c, t) if a.split()[0] != b.split()[0] and b.split()[0] == "1"); l = sum(1 for a, b in zip(c, t) if a.split()[0] != b.split()[0] and b.split()[0] != "1")
    print(f"stk5sup: {name} ({len(c)} pairs, seeds {' '.join(map(str, seeds))}): {r.stdout.strip()} | {g} gained, {l} lost")
for s in (4, 5, 1, 2, 3): look(f"seed{s}", [s])
look("clean", [4, 5]); look("selected", [1, 2, 3]); look("all", [1, 2, 3, 4, 5])
PY
