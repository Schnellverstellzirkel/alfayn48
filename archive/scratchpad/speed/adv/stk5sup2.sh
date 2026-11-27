#!/bin/bash
# stk5sup2 (architecture agent 2026-11-27 05:35): stk5sup with two holds. (1) A seed whose first missing chunk waits for its CPU
# rescue (rescue/sF_cC.txt exists, t_cC.out does not) is not started again: every card try of that chunk fails (1952 MiB + 64 MiB do
# not fit next to the f94 server). (2) Seed 3 starts only when seed 5 runs or has read, or seeds 1 and 4 have read, so seed 5 gets
# the next card slot ahead of seed 3 (coordinator); the uni6x_nd2 arm (value 61) starts again only when seed 5 has read (06:20: a lone
# client plays a chunk in 4.7 min, a paired one in 8.25, so seed 5 alone after seed 3 ends reads the clean pool sooner) and seed 3 runs or has read.
# From stk5sup:
# architecture agent 2026-11-27 03:40 (coordinator 03:22/03:27): supervisor of the stack5 headline seeds. The running pairretry processes keep
# the old code (6 tries in all, card failures counted). When one of them ends without its seed's read, the seed is started again with the
# new pairretry.sh (card failures not counted, G2048_ALLOCWAIT 900), with stack5go's own arguments; it resumes at the first missing chunk.
# When all five seeds have read, the pools are read the way stack5go.sh reads them (its own pooling may run before a restarted seed ends).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do unset $v; done
declare -A V=([4]=67.05 [5]=67.04 [1]=67.03 [2]=67.02 [3]=67.01)
done_s() { grep -q "^pairtest stack5_empty_$1: 4000 of 4000" $A/stack5_$1.txt 2>/dev/null; }
first_missing() { local d=$M/pairtest/stack5_empty_$1 c f; for c in $(seq 0 15); do f=$((c * 250)); [ -f $d/t_c$f.out ] && [ "$(wc -l < $d/t_c$f.out)" = 250 ] || { echo $f; return; }; done; echo none; }
pending() { local f; f=$(first_missing $1); [ "$f" != none ] && [ -f $A/rescue/s${1}_c$f.txt ] && ! grep -qE "^rescue: .*(failed|games)" $A/rescue/s${1}_c$f.txt; }
live() { pgrep -f "pairretry.sh stack5_empty_$1 " > /dev/null || pgrep -f "runahead.sh $1$" > /dev/null; }   # 07:50: runahead.sh SEED counts as live
said=""
while true; do
  n=0
  for s in 4 5 1 2 3; do
    if done_s $s; then n=$((n + 1)); continue; fi
    live $s && continue
    if pending $s; then case " $said " in *" p$s "*) ;; *) echo "stk5sup2: seed $s waits for its CPU rescue of chunk $(first_missing $s) ($(date +%H:%M))"; said="$said p$s";; esac; continue; fi
    if [ $s = 3 ] && ! { done_s 5 || live 5 || { done_s 1 && done_s 4; }; }; then case " $said " in *" h3 "*) ;; *) echo "stk5sup2: seed 3 held until seed 5 runs ($(date +%H:%M))"; said="$said h3";; esac; continue; fi
    mk=; [ $s -ge 4 ] && mk=--make-control
    echo "stk5sup2: seed $s has no pairretry and no read, started again with pairretry.sh ($(date +%H:%M))"
    setsid nohup bash $A/pairretry.sh stack5_empty_$s runs/player_stack5.conf 4000 $s --looks 1 --name stack5_empty_$s $mk --ram 6 --gpu 900 --value ${V[$s]} --kind speed >> $A/stack5_$s.txt 2>&1 < /dev/null &
    sleep 20
  done
  if ! grep -q "^pairtest stack4u6nd2_own26880_1: 5790 of" $A/stack4u6nd2.txt 2>/dev/null && ! pgrep -f "pairretry.sh stack4u6nd2_own26880_1 " > /dev/null \
     && done_s 5 && { done_s 3 || live 3; }; then
    echo "stk5sup2: the uni6x_nd2 arm started again at value 61 ($(date +%H:%M))"
    setsid nohup bash $A/pairretry.sh stack4u6nd2_own26880_1 runs/player_stack4u6nd2.conf 5790 1 $M/pools/own/own26880.bin --looks 1 --name stack4u6nd2_own26880_1 --ram 6 --gpu 900 --value 61 --kind speed >> $A/stack4u6nd2.txt 2>&1 < /dev/null &
  fi
  [ $n -eq 5 ] && break
  sleep 60
done
echo "stk5sup2: all five seeds have read ($(date +%H:%M))"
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
    print(f"stk5sup2: {name} ({len(c)} pairs, seeds {' '.join(map(str, seeds))}): {r.stdout.strip()} | {g} gained, {l} lost")
for s in (4, 5, 1, 2, 3): look(f"seed{s}", [s])
look("clean", [4, 5]); look("selected", [1, 2, 3]); look("all", [1, 2, 3, 4, 5])
PY
