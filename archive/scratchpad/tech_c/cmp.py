# cmp.py BASE_SCORE STRONG_SCORE [OUT]: boards where the strong judge's best move differs from the played move (rung 3)
# Score lines: hex game t left won sum played_hex empty recog | sL sR sU sD
import sys
def slide(row):
    t = [v for v in row if v]; out = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i+1]: out.append(t[i] + 1); i += 2
        else: out.append(t[i]); i += 1
    return out + [0] * (4 - len(out))
def cells(b): return [(b >> (4*i)) & 15 for i in range(16)]
def enc(c): return sum(v << (4*i) for i, v in enumerate(c))
def move(b, d):
    c = cells(b); n = [0] * 16
    for r in range(4):
        idx = [r*4+k for k in range(4)] if d < 2 else [k*4+r for k in range(4)]
        if d in (1, 3): idx = idx[::-1]
        for i, v in zip(idx, slide([c[i] for i in idx])): n[i] = v
    return enc(n)
def load(f):
    o = {}
    for l in open(f):
        a, s = l.split('|'); w = a.split(); sc = [None if x == 'nan' else float(x) for x in s.split()]
        o[(int(w[1]), int(w[2]), int(w[4]))] = (w, sc)
    return o
B = load(sys.argv[1]); S = load(sys.argv[2])
n = agree_base = dis = 0; rows = []
for k, (w, sb) in B.items():
    if k not in S: continue
    ss = S[k][1]; b = int(w[0], 16); x = int(w[6], 16)
    pd = [d for d in range(4) if move(b, d) == x]
    assert pd, "played move not found"
    pd = pd[0]
    legal = [d for d in range(4) if sb[d] is not None]
    if len(legal) < 2: continue
    n += 1
    bb = max(legal, key=lambda d: sb[d]); sd = max(legal, key=lambda d: ss[d])
    agree_base += bb == pd
    if sd != pd:
        dis += 1; rows.append((w, pd, sd, ss[sd] - ss[pd], sb[pd] - sb[sd]))
print(f"boards with 2+ moves {n} | rung-3 score picks the played move {agree_base} | strong disagrees {dis} ({100*dis/max(n,1):.1f}%)")
if len(sys.argv) > 3:
    with open(sys.argv[3], 'w') as f:
        for w, pd, sd, gs, gb in rows: f.write(f"{' '.join(w[:7])} {pd} {sd} {gs:.2f} {gb:.2f}\n")
