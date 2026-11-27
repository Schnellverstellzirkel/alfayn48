import sys, collections
exec(open(sys.argv[0].replace('tech_lock.py','tech_view.py')).read().split("gi = int")[0])
LINES = [[r*4+k for k in range(4)] for r in range(4)] + [[k*4+c for k in range(4)] for c in range(4)]
def locked(b, top=5):
    # a full line of 4 small tiles (exponent <= top) with no equal neighbours inside the line
    c = cells(b); out = []
    for L in LINES:
        v = [c[i] for i in L]
        if all(0 < x <= top for x in v) and all(v[i] != v[i+1] for i in range(3)): out.append(tuple(L))
    return out
lost = [g for g in games if not alive(g[-1])]; won = [g for g in games if alive(g[-1])]
top = int(sys.argv[2]) if len(sys.argv) > 2 else 2
print("top exponent", top)
print("lost end boards with a locked line:", sum(bool(locked(g[-1], top)) for g in lost), "of", len(lost))
for name, gs in (("lost", lost), ("won", won)):
    tot = collections.Counter(); lk = collections.Counter()
    for g in gs:
        for b in g[0:-1:2]:
            s = tsum(b); band = min((s - 31744) // 256, 4)
            tot[band] += 1; lk[band] += bool(locked(b, top))
    print(name, "share of boards to move with a locked line, by band of 256 from 31744:", [f"{100*lk[k]/max(tot[k],1):.2f}%" for k in range(5)])
# in lost games: the last stretch of consecutive boards with a locked line ending at death; and the first appearance in last 50
runs = []
for g in lost:
    bs = g[0:-1:2] + [g[-1]]; n = 0
    for b in reversed(bs):
        if locked(b, top): n += 1
        else: break
    runs.append(n)
print("lost: length of the final run of boards with a locked line:", sorted(runs))
# per-game: did a locked line ever appear after 32000, and the outcome
for thr in (32000,):
    a = collections.Counter()
    for name, gs in (("lost", lost), ("won", won)):
        for g in gs:
            ev = any(locked(b, top) for b in g[0:-1:2] if tsum(b) >= thr)
            a[(name, ev)] += 1
    print(a)
# conditional: after a locked line appears (not at death), how often the game dies within 20 moves
hit = collections.Counter()
for name, gs in (("lost", lost), ("won", won)):
    for g in gs:
        bs = g[0:-1:2]
        for t, b in enumerate(bs):
            if locked(b, top) and (t == 0 or not locked(bs[t-1], top)):
                left = len(bs) - t
                hit[(name, 'dies<=10' if name == 'lost' and left <= 10 else 'later')] += 1
print("onsets of a locked line:", dict(hit))
