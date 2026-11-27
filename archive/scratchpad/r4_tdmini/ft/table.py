# reads ft/*.log and prints one line per run: scores at the main points, first grid point where S2 passes 0.5 and 0.9, lowest row score
import re, sys, glob, os
O = os.path.dirname(os.path.abspath(__file__))
names = sys.argv[1:] or sorted(os.path.basename(f)[:-4] for f in glob.glob(O + '/*.log'))
main = [0, 100000, 300000, 1000000, 3000000, 10000000]
def fmt(g): return ('%gM' % (g / 1e6)) if g >= 1e6 else ('%gk' % (g / 1e3))
for n in names:
    pts = []
    for l in open(O + '/' + n + '.log'):
        m = re.match(r'games\s+(\d+)\s+S1 row ([\d.]+)\s+S2 best ([\d.]+)\s+S3 random ([\d.]+).*?(\d+) games/s', l)
        if m: pts.append((int(m.group(1)), float(m.group(2)), float(m.group(3)), float(m.group(4)), int(m.group(5))))
    if not pts: print(n, 'no data'); continue
    d = {p[0]: p for p in pts}
    cells = ['%s %.3f/%.3f/%.3f' % (fmt(g), d[g][1], d[g][2], d[g][3]) for g in main if g in d]
    def cross(th):
        for p in pts:
            if p[0] > 0 and p[2] >= th: return fmt(p[0])
        return 'never (<= %s)' % fmt(pts[-1][0])
    lo = min(pts, key=lambda p: p[1])
    sp = [p[4] for p in pts if p[0] > 0]
    print('%-9s %s | S2>=0.5 at %s, >=0.9 at %s | row min %.3f at %s, last %.3f | last point %s, %d games/s' % (n, '  '.join(cells), cross(0.5), cross(0.9), lo[1], fmt(lo[0]), pts[-1][1], fmt(pts[-1][0]), sp[-1] if sp else 0))
