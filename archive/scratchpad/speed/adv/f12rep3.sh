#!/bin/bash
# architecture agent 2026-11-26 19:05: replay test of data's 529 new free12 certificates (it4_certs_fbnew12.bin: far and both, free12 walls,
# tile sums 30780 to 31712, no key shared with f12_fb.cs), on the stack (coordinator 15:10: arms against the stack, not live). Two arms on
# the same 12,000 base games from empty (seeds 1 to 3) followed to 30720: s5 = runs/player_stack5.conf (its store f12_fb.cs, 1,924) and
# s5n = the same with M/mstore/f12_fbn.cs (the union, 2,453, md5 c1eaf72a). Both with --srclog. Byte check: every game where s5n leaves s5
# leaves it at a store move (code 1, table 7). Read: s5n against s5, luck-adjusted and plain (runs/pairtest.py look).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM G2048_S3VETO G2048_DEATHVETOHI G2048_DEATHVETO G2048_DEATHVETOALL
T=$M/traces/base/c_a81d905e0877_empty_4000; R=$M/pairtest/f12rep3; mkdir -p $R
grep -c "^export G2048_F12=\$M/mstore/f12_fb.cs$" runs/player_stack5.conf | grep -q "^1$" || { echo "f12rep3: stack5 has no single f12_fb.cs line"; exit 3; }
[ -s $R/s5n.conf ] || sed 's|^export G2048_F12=\$M/mstore/f12_fb.cs$|export G2048_F12=$M/mstore/f12_fbn.cs   # f12rep3 arm: f12_fb.cs plus data'"'"'s 529 new free12 certificates|' runs/player_stack5.conf > $R/s5n.conf
[ -s $R/s5.conf ] || cp runs/player_stack5.conf $R/s5.conf
for arm in s5 s5n; do D=$R/$arm; mkdir -p $D
for s in 1 2 3; do for f in 0 1000 2000 3000; do [ -s $D/s${s}_$f.out ] && continue
  PLAYER_CONF=$R/$arm.conf bash runs/player.sh 1000 $s $D/s${s}_$f.part "" --first $f --follow ${T}_$s.tr:${T}_$s.out:30720 --srclog $D/s${s}_$f.src > $D/s${s}_$f.run 2>&1 \
    && mv $D/s${s}_$f.part $D/s${s}_$f.out || { echo "f12rep3: $arm s$s chunk $f failed: $(tail -1 $D/s${s}_$f.run | cut -c1-160)"; exit 3; }
done; done; done
python3 - $R <<'PY'
import sys, collections
R = sys.argv[1]; out = {}; first = {}
for arm in ("s5", "s5n"):
    L = []
    for s in (1, 2, 3):
        for f in (0, 1000, 2000, 3000): L += open(f"{R}/{arm}/s{s}_{f}.out").read().splitlines()
    out[arm] = L
open(f"{R}/s5.all.out", "w").write("\n".join(out["s5"]) + "\n"); open(f"{R}/s5n.all.out", "w").write("\n".join(out["s5n"]) + "\n")
bad = 0; fired = 0; diff = 0; flips = []
for si, s in enumerate((1, 2, 3)):
    for f in (0, 1000, 2000, 3000):
        A = collections.defaultdict(list); B = collections.defaultdict(list)
        for arm, Dd in (("s5", A), ("s5n", B)):
            for l in open(f"{R}/{arm}/s{s}_{f}.src"): p = l.split(); Dd[int(p[0])].append((int(p[1]), p[3], int(p[4]), int(p[5])))
        for g in range(f, f + 1000):
            i = 4000 * si + g; a, b = out["s5"][i], out["s5n"][i]
            if a == b: continue
            diff += 1; x, y = sorted(A[g]), sorted(B[g]); k = next((j for j in range(min(len(x), len(y))) if x[j][1] != y[j][1]), None)
            if k is None or not (y[k][2] == 1 and y[k][3] == 7): bad += 1; continue
            fired += 1
            if a.split()[0] != b.split()[0]: flips.append(f"seed {s} game {g}: {'gained' if b.split()[0] == '1' else 'lost'} (first new store move at move {y[k][0]})")
print(f"f12rep3: 12000 games; {diff} differ between s5n and s5, {fired} of them first at a store move, {bad} otherwise (byte check: 0)")
for x in flips: print("f12rep3:", x)
PY
echo "f12rep3: s5n against s5: $(python3 runs/pairtest.py look $R/s5.all.out $R/s5n.all.out 12000 1 1)"
echo "f12rep3 end $(date +%H:%M)"
