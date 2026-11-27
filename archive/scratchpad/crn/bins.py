import sys
meta = [l.split() for l in open(sys.argv[1])]; w1 = [int(l.split()[0]) for l in open(sys.argv[2])]; w2 = [int(l.split()[0]) for l in open(sys.argv[3])]
rows = sorted(zip([float(m[4]) for m in meta], w1, w2))
n = len(rows); print(f"crn: {n} boards | best {sum(w1)/n*100:.2f}% | runner-up {sum(w2)/n*100:.2f}% | runner-up minus best {(sum(w2)-sum(w1))/n*100:+.2f} points")
for q in range(4):
    part = rows[q * n // 4:(q + 1) * n // 4]; k = len(part); d = [b - a for _, a, b in part]
    m = sum(d) / k; sd = (sum((x - m) ** 2 for x in d) / (k - 1)) ** 0.5 / k ** 0.5
    print(f"  margin {part[0][0]:9.1f} to {part[-1][0]:9.1f}: {k} boards | best {sum(a for _, a, _ in part)/k*100:.1f}% | runner-up {sum(b for _, _, b in part)/k*100:.1f}% | difference {m*100:+.2f} +- {sd*100:.2f}")
