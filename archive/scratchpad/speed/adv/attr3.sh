#!/bin/bash
# architecture agent 2026-11-26 12:30: attribution of stack3's changed outcomes (pairtest stack3_empty_3, empty seed 3). The games whose
# 32768 outcome differs from the cached control are replayed one by one with runs/player_stack3.conf and --srclog (the out line must
# equal the pairtest's). The first move where the arm's afterstate differs from the control's (control --tracex trace) names the source:
# srclog code 12 = the ENVUM veto, 15 = s3veto, code 1 with table 7 = the free12 store, table 1 = uni8q answered by u8m_CD, other codes =
# the search or a table whose move differs because the game's search caches differ (no component of its own).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
P=$M/pairtest/stack3_empty_3; C=$M/traces/base/c_a81d905e0877_empty_4000_3; D=$M/pairtest/stack3_attr; mkdir -p $D
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM G2048_S3VETO G2048_DEATHVETOHI
python3 - $P/treat.out $C.out $D/games.txt <<'PY'
import sys; a = [l.split()[0] for l in open(sys.argv[1])]; c = [l.split()[0] for l in open(sys.argv[2])][:len(a)]
g = [i for i in range(len(a)) if a[i] != c[i]]; open(sys.argv[3], "w").write("".join(f"{i} {a[i]}\n" for i in g)); print(f"attr3: {len(g)} games with another outcome, {sum(a[i] == '1' for i in g)} gained")
PY
t0=$(date +%s)
while read g w; do [ -s $D/g$g.src ] && continue
  PLAYER_CONF=runs/player_stack3.conf bash runs/player.sh 1 3 $D/g$g.out "" --first $g --srclog $D/g$g.src > /dev/null 2>&1 || echo "attr3: game $g failed"
done < $D/games.txt
echo "attr3: replays in $(( $(date +%s) - t0 )) s"
python3 - $D $P/treat.out $C.tr <<'PY'
import sys, numpy as np, collections
D, tout, ctr = sys.argv[1], sys.argv[2], sys.argv[3]
T = [l for l in open(tout)]; t = np.fromfile(ctr, dtype="<u8"); z = np.flatnonzero(t == 0); st = np.concatenate([[0], z[:-1] + 1])
name = lambda c, u: {12: "ENVUM veto", 15: "s3veto", 13: "deathveto", 14: "deathvetoall"}.get(c) or ("free12 store" if u == 7 else "u8m_CD (table 1)" if u == 1 and c in (1, 2, 3) else f"search or table (code {c}, table {u})")
tally = collections.defaultdict(lambda: [0, 0]); rows = []
for l in open(D + "/games.txt"):
    g, w = int(l.split()[0]), l.split()[1]
    try: o = open(f"{D}/g{g}.out").read()
    except FileNotFoundError: print(f"attr3: game {g}: no replay"); continue
    same = o.split()[:4] == T[g].split()[:4]
    S = sorted((int(x[1]), int(x[2], 16), int(x[3], 16), int(x[4]), int(x[5])) for x in (r.split() for r in open(f"{D}/g{g}.src")))
    cg = t[st[g]:z[g]]; cb, cx = cg[0::2], cg[1::2]
    k = next((i for i, (m, b, x, c, u) in enumerate(S) if i >= len(cx) or x != cx[i]), None)
    if k is None: rows.append((g, w, "no divergence found", same)); continue
    m, b, x, c, u = S[k]; ts = sum(1 << ((b >> (4 * j)) & 15) for j in range(16) if (b >> (4 * j)) & 15)
    src = name(c, u); tally[src][0 if w == "1" else 1] += 1; rows.append((g, w, f"move {m} sum {ts} {src} (board equal to the control's: {k < len(cb) and b == cb[k]})", same))
for r in rows: print(f"attr3: game {r[0]} {'gained' if r[1] == '1' else 'lost'}: {r[2]}{'' if r[3] else ' | REPLAY DIFFERS'}")
for s, (gn, ls) in sorted(tally.items(), key=lambda x: -sum(x[1])): print(f"attr3: {s}: {gn} gained, {ls} lost")
PY
echo "attr3 end $(date +%H:%M)"
