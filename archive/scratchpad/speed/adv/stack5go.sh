#!/bin/bash
# architecture agent 2026-11-26 18:30: the from-empty headline test of runs/player_stack5.conf (coordinator 18:15). stack5go.sh TABLES
# (TABLES: comma list of the table numbers whose masks stack5 swaps, for the byte check). (1) Byte check of the first chunk: 250 games of
# empty seed 1 with --srclog; every game must equal the cached live control or leave it at a stack part (stk5chk.py). (2) 20,000 pairs
# against the live player.conf, 4,000 a seed, each through pairretry.sh: the clean seeds 4 and 5 first (no keep decision read them;
# control played first into the catalog), then the selected seeds 1, 2 and 3 (cached controls). Coordinator 18:50: the headline claim rests
# on the clean pool (seeds 4 and 5, 8,000 pairs); seeds 1 to 3 are reported as the selected pool. Values 63.05 down to 63.01 keep that order.
# (3) Reads: each seed, the clean pool, the selected pool, and all five (runs/pairtest.py look).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM G2048_S3VETO G2048_DEATHVETOHI G2048_DEATHVETO G2048_DEATHVETOALL
D=$A/stk5chk; rm -rf "${D:?}"; mkdir -p $D; C=$M/traces/base/c_a81d905e0877_empty_4000_1
runs/qrun.sh speed 1 6 --timed --gpu 900 --gshared f94:5800 --shared f94:6 --value 67.1 --est 1200 -- env G2048_MSMISS=1 PLAYER_CONF=runs/player_stack5.conf bash runs/player.sh 250 1 $D/arm.out "" --first 0 --srclog $D/arm.src > $D/run.txt 2>&1
tail -1 $D/run.txt | cut -c1-200
python3 $A/stk5chk.py $D $C.tr $C.out "$1" | tee $D/chk.txt
grep -q "^stk5chk: 250 games: .* 0 otherwise" $D/chk.txt || { echo "stack5go: byte check not clean, no headline test $(date +%H:%M)"; exit 3; }
for sv in 4:67.05 5:67.04 1:67.03 2:67.02 3:67.01; do s=${sv%%:*}; v=${sv##*:}
  mk=; [ $s -ge 4 ] && mk=--make-control
  bash $A/pairretry.sh stack5_empty_$s runs/player_stack5.conf 4000 $s --looks 1 --name stack5_empty_$s $mk --ram 6 --gpu 900 --value $v --kind speed > $A/stack5_$s.txt 2>&1 &
  sleep 20
done
wait
grep -h "^pairtest " $A/stack5_[12345].txt | cut -c1-250
python3 - $M <<'PY'
import sys, re, subprocess
M = sys.argv[1]; C, T = [], []
for s in (1, 2, 3, 4, 5):
    d = f"{M}/pairtest/stack5_empty_{s}"; cb = re.search(r"control (\S+)", open(d + "/result.txt").readline()).group(1)
    c = open(cb).read().splitlines()[:4000]; t = open(d + "/treat.out").read().splitlines(); assert len(c) == len(t) == 4000, (s, len(c), len(t)); C += c; T += t
# Keep decisions already read on these empty seeds (coordinator 18:40): seed 1 stack1 (u8m_CD + ENVUM kept), seed 2 stack2 (the store),
# seed 3 stack3 and its attribution (the store split); seeds 1 to 3 also hold the 12,000 base games of tech A's ENVUM replays and of the
# free12 store replay test. u8m_CD's own test was empty seed 20261125, dvwin's reads were own16384 seeds 1 and 3 and empty 30010 to 30025,
# the table arms own23552 and own26880 (pools from the rung-4 games of 11-20 and 11-21). Seeds 4 and 5 (new controls): no keep decision read them.
def look(name, seeds):
    c = sum((C[4000 * (s - 1):4000 * s] for s in seeds), []); t = sum((T[4000 * (s - 1):4000 * s] for s in seeds), [])
    fc, ft = f"{M}/pairtest/stack5_ctl_{name}.out", f"{M}/pairtest/stack5_treat_{name}.out"
    open(fc, "w").write("\n".join(c) + "\n"); open(ft, "w").write("\n".join(t) + "\n")
    r = subprocess.run(["python3", "runs/pairtest.py", "look", fc, ft, str(len(c)), "1", "1"], capture_output=True, text=True)
    print(f"stack5go: {name} ({len(c)} pairs, seeds {' '.join(map(str, seeds))}): {r.stdout.strip()}")
for s in (4, 5, 1, 2, 3): look(f"seed{s}", [s])
look("clean", [4, 5]); look("selected", [1, 2, 3]); look("all", [1, 2, 3, 4, 5])
PY
echo "stack5go end $(date +%H:%M)"
