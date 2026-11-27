# data agent 2026-11-27 03:15: where the real stack5 losses of the window after 31744 die (stk5chk arm.src, as stk5stretch.py): the chooser
# and tile sum of each lost game's last move, the length of the run of sq8y moves (table 0, code 1 to 3) it closes, and the sum where the
# game first leaves u8m_CD for sq8y. Also sq8y's span in the won games.
import sys, collections
f = sys.argv[1]; seq = {}; done = set()
def ts(b): return sum(1 << n for n in ((b >> (4 * i)) & 15 for i in range(16)) if n)
def cnt(b, v): return sum(((b >> (4 * i)) & 15) == v for i in range(16))
for l in open(f):
    p = l.split(); g = int(p[0])
    if g in done: continue
    b = int(p[2], 16)
    if g not in seq:
        if ts(b) < 31744 or not all(cnt(b, v) >= 1 for v in (14, 13, 12)) or cnt(b, 11) != 1: continue
        seq[g] = []
    a = int(p[3], 16); seq[g].append((int(p[4]), int(p[5]), ts(b), sum(((a >> (4 * i)) & 15) == 0 for i in range(16))))
    if cnt(a, 11) >= 2: done.add(g)
lost = [g for g in seq if g not in done]; print(f'{len(seq)} games in the window, {len(lost)} lost')
def ch(s, t): return 'u8m_CD' if t == 1 and 1 <= s <= 3 else 'sq8y' if t == 0 and 1 <= s <= 3 else {0: 'search', 5: 'frame', 6: 'envelope', 12: 'ENVUM'}.get(s, f'code {s} table {t}')
c = collections.Counter(); band = collections.Counter(); insq = 0
for g in lost:
    v = seq[g]; s, t, x, e = v[-1]; c[ch(s, t)] += 1; band[(x - 31744) // 64 * 64 + 31744] += 1
    run = 0
    for s2, t2, _, _ in reversed(v):
        if ch(s2, t2) == 'sq8y': run += 1
        else: break
    first = next((x2 for s2, t2, x2, _ in v if ch(s2, t2) == 'sq8y'), None)
    insq += run > 0
    print(f'  game {g}: last move {ch(s, t)} at sum {x}, {e} empty after it; sq8y run at the end {run} moves; first sq8y move at sum {first}; {len(v)} moves in the window')
print('last move by chooser:', dict(c)); print('last move by 64-sum band:', dict(sorted(band.items())))
print(f'{insq} of {len(lost)} losses end inside an sq8y run')
sp = [(next((x for s, t, x, _ in v if ch(s, t) == 'sq8y'), None), next((x for s, t, x, _ in reversed(v) if ch(s, t) == 'sq8y'), None)) for g, v in seq.items() if g in done]
sp = [x for x in sp if x[0]]; import statistics as st
print(f'won games with sq8y moves: {len(sp)} of {len(done)}; first sq8y sum median {st.median(x[0] for x in sp)}, range {min(x[0] for x in sp)} to {max(x[0] for x in sp)}; last sq8y sum median {st.median(x[1] for x in sp)}')
