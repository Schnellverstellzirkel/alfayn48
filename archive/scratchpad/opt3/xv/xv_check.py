# same-values check: the 2,000 boards of the 11-27 sq8y probe against the re-solve
import sys
o = {l[:16]: l.split() for l in open(sys.argv[1])}; n = {l[:16]: l.split() for l in open(sys.argv[2])}
c = [k for k in o if k in n]; d = max(max(abs(float(a) - float(b)) for a, b in zip(o[k][1:6], n[k][1:6])) for k in c)
print(f'check: {len(c)} of {len(o)} old boards found, largest difference over value and four move values {d:.2e}')
