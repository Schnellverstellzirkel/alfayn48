#!/bin/bash
# architecture agent 2026-11-26 13:50: the free12 store's tight replay test (coordinators 13:30 and 13:45), two arms on the same replay:
# fb = runs/player_f12fb.conf (the far-and-both cut, 1,924 certificates, the main arm) and full = runs/player_f12only.conf (5,024).
# The 12,000 base games from empty (seeds 1 to
# 3) are replayed from their traces to tile sum 30720 and played live from there by runs/player_f12only.conf (live conf + G2048_F12) with
# --srclog. Byte check: every game without a store move (srclog code 1, table 7) equals the base bytes. Read: luck-adjusted (luckpair.py
# weights fitted on the 12,000 base games) and plain differences, all games and split by the tile sum of the game's first store move
# (under 31718, 31718 and up).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
T=$M/traces/base/c_a81d905e0877_empty_4000; R=$M/pairtest/f12rep
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM G2048_S3VETO G2048_DEATHVETOHI
for arm in fb:player_f12fb full:player_f12only; do D=$R/${arm%%:*}; mkdir -p $D
for s in 1 2 3; do for f in 0 1000 2000 3000; do [ -s $D/s${s}_$f.out ] && continue
  PLAYER_CONF=runs/${arm##*:}.conf bash runs/player.sh 1000 $s $D/s${s}_$f.part "" --first $f --follow ${T}_$s.tr:${T}_$s.out:30720 --srclog $D/s${s}_$f.src > $D/s${s}_$f.run 2>&1 \
    && mv $D/s${s}_$f.part $D/s${s}_$f.out || { echo "f12rep: s$s chunk $f failed: $(tail -1 $D/s${s}_$f.run | cut -c1-160)"; exit 3; }
  echo "f12rep: ${arm%%:*} s$s chunk $f done $(date +%H:%M)"; done; done
echo "f12rep: arm ${arm%%:*}"
python3 - $D $T <<'PY'
import sys, numpy as np, collections
D, T = sys.argv[1], sys.argv[2]
def rd(lines):
    Dm = np.array([[float(x) for x in l.split()] for l in lines]); NB = 33; L = Dm[:, 4:4 + NB]
    return Dm[:, 0], np.stack([L[:, i:i + 2].sum(1) for i in range(0, NB, 2)], 1)
base, arm, fs = [], [], []
for s in (1, 2, 3):
    b = open(f"{T}_{s}.out").read().splitlines()[:4000]; base += b
    for f in (0, 1000, 2000, 3000):
        a = open(f"{D}/s{s}_{f}.out").read().splitlines(); arm += a; first = {}
        for l in open(f"{D}/s{s}_{f}.src"):
            p = l.split()
            if p[4] == "1" and p[5] == "7":
                g = int(p[0]); bb = int(p[2], 16); ts = sum(1 << ((bb >> (4 * j)) & 15) for j in range(16) if (bb >> (4 * j)) & 15)
                m = int(p[1]); first[g] = min(first.get(g, (m, ts)), (m, ts))
        fs += [first.get(f + i, (None, None))[1] for i in range(len(a))]
n = len(arm); assert n == len(base) == 12000, (n, len(base))
fired = np.array([x is not None for x in fs]); diff = np.array([a != b for a, b in zip(arm, base)])
print(f"f12rep: {n} games, {fired.sum()} with a store move; games without one that differ from the base: {(diff & ~fired).sum()} (byte check: 0)")
print(f"f12rep: fired games that differ from the base: {(diff & fired).sum()} of {fired.sum()}")
ZB, XB = rd(base); Z, X = rd(arm)
keep = XB.std(0) > 0; sd = XB[:, keep].std(0); Am = XB[:, keep] / sd; Am = Am - Am.mean(0)
bw = np.linalg.solve(Am.T @ Am + 1e-2 * n * np.eye(Am.shape[1]), Am.T @ (ZB - ZB.mean()))
YB = ZB - (XB[:, keep] / sd) @ bw; Y = Z - (X[:, keep] / sd) @ bw; d = Y - YB; dp = Z - ZB
fsum = np.array([x if x is not None else -1 for x in fs])
for nm, m in (("all games", np.ones(n, bool)), ("first store move under 31718", fired & (fsum < 31718)), ("first store move at 31718 and up", fired & (fsum >= 31718)), ("first store move under 31714 (data's far store)", fired & (fsum < 31714)), ("first store move at 31714 and up", fired & (fsum >= 31714))):
    k = int(m.sum()); g = int(((Z == 1) & (ZB == 0) & m).sum()); l = int(((Z == 0) & (ZB == 1) & m).sum())
    if k == 0: print(f"f12rep: {nm}: no games"); continue
    print(f"f12rep: {nm}: {k} games | adjusted {100 * d[m].sum() / n:+.3f} +- {100 * d[m].std(ddof=1) * np.sqrt(k) / n:.3f} points of the 12,000 | plain {100 * dp[m].sum() / n:+.3f} | {g} gained, {l} lost")
PY
done
echo "f12rep end $(date +%H:%M)"
