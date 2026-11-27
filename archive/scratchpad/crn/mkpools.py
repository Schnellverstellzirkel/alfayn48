# networks agent 2026-11-25: from mvals output, the top two moves of each pool board and their children (one fixed 2 spawn, shared cell when possible)
import sys, struct
src, o1, o2, meta = sys.argv[1:5]
def parse(s):
    b = 0
    for r, row in enumerate(s.strip().split('/')):
        for c, t in enumerate(row.split()):
            if t != '.': b |= int(t) << (4 * (4 * r + c))
    return b
boards = []; cur = None
for ln in open(src):
    if ln.startswith('board'): cur = []; boards.append(cur)
    elif ln.strip().startswith('move') and cur is not None:
        p = ln.split(); d = int(p[1].rstrip(':')); sc = float(p[3]); aft = parse(ln.split('after', 1)[1]); cur.append((sc, d, aft))
def empt(b): return [i for i in range(16) if (b >> (4 * i)) & 15 == 0]
f1, f2, fm = open(o1, 'wb'), open(o2, 'wb'), open(meta, 'w'); n = 0
for i, mv in enumerate(boards):
    if len(mv) < 2: continue
    mv.sort(reverse=True); (s1, d1, a1), (s2, d2, a2) = mv[0], mv[1]
    e1, e2 = empt(a1), empt(a2); both = [c for c in e1 if c in e2]
    c1 = both[0] if both else e1[0]; c2 = both[0] if both else e2[0]
    f1.write(struct.pack('<Q', a1 | (1 << (4 * c1)))); f2.write(struct.pack('<Q', a2 | (1 << (4 * c2))))
    fm.write(f"{n} {i} {d1} {d2} {s1 - s2:.1f} {int(bool(both))}\n"); n += 1
print(f"mkpools: {len(boards)} boards read, {n} with two legal moves")
