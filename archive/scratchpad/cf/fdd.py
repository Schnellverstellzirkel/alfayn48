# cf/fdd.py: at the first difference of each game (arm against base), the exact D2 of the base's and the arm's afterstate.
# Says whether the danger term moved play where danger exists, or only flipped near-ties elsewhere. usage: fdd.py BASE.tr ARM.tr
import sys, struct, collections
def games(f):
    d = open(f, 'rb').read(); v = struct.unpack('<%dQ' % (len(d) // 8), d); gs, cur = [], []
    for x in v:
        if x == 0: gs.append(cur); cur = []
        else: cur.append(x)
    return gs
def rows(b): return [[(b >> (4 * (4 * r + c))) & 15 for c in range(4)] for r in range(4)]
def pack(g): return sum(g[r][c] << (4 * (4 * r + c)) for r in range(4) for c in range(4))
def sl(line):
    t = [x for x in line if x]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1]: o.append(t[i] + 1); i += 2
        else: o.append(t[i]); i += 1
    return o + [0] * (4 - len(o))
def mv(b, d):
    g = rows(b)
    if d == 0: g = [sl(r) for r in g]
    elif d == 1: g = [sl(r[::-1])[::-1] for r in g]
    else:
        cols = [[g[r][c] for r in range(4)] for c in range(4)]
        cols = [sl(c) if d == 2 else sl(c[::-1])[::-1] for c in cols]
        g = [[cols[c][r] for c in range(4)] for r in range(4)]
    return pack(g)
def emp(x): return [i for i in range(16) if (x >> (4 * i)) & 15 == 0]
def alive(b): return any(mv(b, d) != b for d in range(4))
def d1(x):
    c = emp(x)
    if not c: return 1.0
    return sum(p for i in c for e, p in ((1, .9), (2, .1)) if not alive(x | (e << (4 * i)))) / len(c)
def d2(x):
    c = emp(x)
    if len(c) > 2: return 0.0
    if not c: return 1.0
    s = 0.0
    for i in c:
        for e, p in ((1, .9), (2, .1)):
            b = x | (e << (4 * i)); s += p * max([1 - d1(mv(b, d)) for d in range(4) if mv(b, d) != b] or [0.0])
    return 1 - s / len(c)
if __name__ == "__main__":
  bt, at = games(sys.argv[1]), games(sys.argv[2]); c = collections.Counter()
  for b, a in zip(bt, at):
      for i in range(0, min(len(b), len(a)) - 1, 2):
          if b[i] != a[i]: c['board first'] += 1; break
          if b[i + 1] != a[i + 1]:
              db, da = d2(b[i + 1]), d2(a[i + 1])
              c['both D2 = 0' if db == 0 and da == 0 else ('arm lower D2' if da < db else ('arm higher D2' if da > db else 'equal D2 above 0'))] += 1; break
  for k, v in c.most_common(): print('first difference: %s: %d' % (k, v))
