#!/bin/bash
# lsarm.sh UNTIL (architecture agent, 2026-11-23, the coordinator's call (b)): the shallow luck column (G2048_LUCKSHALLOW=1: depth 1 for the
# luck column of moves no search chose) against the full one, on one paired set: base against CUT x1 (G2048_LEAFCUT=1774:9053:0:0),
# 2000 games of own/split28672 seed 52, live conf, N/luck_ls = luck_cut + the flag + the par_games fix. Order: base full, arm full, base shallow,
# arm shallow, each timed. Check first: 30 games of luck_ls unset = luck_cut bytes. Adopt for screens if (se_new / se_old)^2 x (cost_new / cost_old) < 1.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf; P=$M/pools/own/split28672.bin; G=2000; SD=52; D=$N/ls; mkdir -p $D
unset G2048_LEAFCUT G2048_LUCKSHALLOW
PLAYER_BIN=$N/luck_cut bash runs/player.sh 30 $SD $D/c_cut.out $P > /dev/null 2>&1; PLAYER_BIN=$N/luck_ls bash runs/player.sh 30 $SD $D/c_ls.out $P > /dev/null 2>&1
cmp -s $D/c_cut.out $D/c_ls.out && echo "check: luck_ls unset = luck_cut bytes on 30 games" || { echo "check: luck_ls unset DIFFERS from luck_cut, stop"; exit 0; }
export PLAYER_BIN=$N/luck_ls
for r in base_full arm_full base_sh arm_sh; do [ -s $D/$r.out ] && continue; t0=$(date +%s)
  ( case $r in arm_*) export G2048_LEAFCUT=1774:9053:0:0;; esac; case $r in *_sh) export G2048_LUCKSHALLOW=1;; esac
    timeout $(( END - $(date +%s) - 5 )) bash runs/player.sh $G $SD $D/$r.part.out $P > /dev/null 2>&1 ) && [ $(wc -l < $D/$r.part.out) -eq $G ] && mv $D/$r.part.out $D/$r.out \
    && echo "$r: $(( $(date +%s) - t0 )) s wall | $(grep -h 'requests to the GPU' $D/$r.part.log $D/$r.log 2>/dev/null | head -1 | cut -c1-160)" || { echo "$r stopped at $(date +%H:%M)"; exit 0; }; done
for m in full sh; do echo "== column $m: base against CUT x1, $G pairs"; python3 runs/luckfit.py $D/base_$m.out --pair $D/arm_$m.out 2>&1 | tail -3; done
python3 - $D <<'PY'
import sys
d = sys.argv[1]
def cols(p): return [l.split() for l in open(p)]
for a in ("base", "arm"):
    f, s = cols(f"{d}/{a}_full.out"), cols(f"{d}/{a}_sh.out")
    same = sum(1 for x, y in zip(f, s) if x[0] == y[0] and x[-1] == y[-1])
    print(f"{a}: {same} of {len(f)} games with the same win and final tile sum in both columns (play must be unchanged)")
PY
echo "slot exit $(date +%H:%M)"
