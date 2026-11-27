# networks agent 2026-11-26: per board paired d8 minus ours on the win over REPS replicates; share better or worse at 2 se; by k and pattern
import sys, math, collections
meta = [l.split() for l in open(sys.argv[1])]; wa = [int(l.split()[0]) for l in open(sys.argv[2])]; wb = [int(l.split()[0]) for l in open(sys.argv[3])]
nb = len(meta); R = len(wa) // nb if nb else 0
assert R * nb == len(wa) == len(wb), (nb, len(wa), len(wb))
rows = []
for i, m in enumerate(meta):
    d = [wb[i * R + r] - wa[i * R + r] for r in range(R)]; mu = sum(d) / R
    sd = math.sqrt(sum((x - mu) ** 2 for x in d) / (R - 1)) / math.sqrt(R)
    pa = sum(wa[i * R:(i + 1) * R]) / R
    rows.append((m, mu, sd, pa))
def summ(rs, name):
    if not rs: return
    k = len(rs); mu = sum(r[1] for r in rs) / k; se = math.sqrt(sum((r[1] - mu) ** 2 for r in rs) / max(k - 1, 1) / k)
    better = sum(1 for r in rs if r[1] > 2 * r[2] and r[2] > 0); worse = sum(1 for r in rs if r[1] < -2 * r[2] and r[2] > 0)
    print(f"  {name:28s} {k:5d} boards | ours {sum(r[3] for r in rs)/k*100:5.1f}% | d8 minus ours {mu*100:+6.2f} +- {se*100:.2f} | d8 better at 2 se {better/k*100:5.1f}% ({better}) | worse {worse/k*100:5.1f}% ({worse})")
print(f"read: {nb} boards with a different d8 move, {R} paired games each")
summ(rows, "all")
for key, idx in (("k", 3), ("pattern", 5), ("d8 source", 8)):
    g = collections.defaultdict(list)
    for r in rows: g[r[0][idx]].append(r)
    print(f" by {key}:")
    for x in sorted(g, key=lambda z: (len(z), z)): summ(g[x], f"{key} {x}")
