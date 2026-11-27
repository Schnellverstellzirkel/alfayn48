# groups.py RES: mean paired gap (strong - played) with its error, by group of the pattern features
import sys, re, math, collections
rows = []
for l in open(sys.argv[1]):
    m = re.search(r'gap ([-+][0-9.]+) \+- ([0-9.]+)', l); f = dict(kv.split('=') for kv in l.split('|')[2].split())
    w = l.split(); rows.append((float(m.group(1)), float(m.group(2)), w, f))
def stage(s):
    s = int(s); return '>=32768' if s >= 32768 else 'last128' if s >= 32640 else '32256-32640' if s >= 32256 else '31744-32256' if s >= 31744 else '<31744'
keys = {
    'outcome': lambda w, f: w[4],
    'stage': lambda w, f: stage(f['sum']),
    'corner': lambda w, f: f['corner'],
    'kinds': lambda w, f: f['kind_a'] + '->' + f['kind_b'],
    'axis': lambda w, f: f['axis'],
    'merges': lambda w, f: 'played more' if int(f['nmerge_a']) > int(f['nmerge_b']) else 'strong more' if int(f['nmerge_b']) > int(f['nmerge_a']) else 'same',
    'empty': lambda w, f: min(int(f['empty']), 3),
}
for name, fn in keys.items():
    g = collections.defaultdict(list)
    for gp, e, w, f in rows: g[fn(w, f)].append((gp, e))
    print(name + ':', ' | '.join(f"{k} n{len(v)} {100*sum(x for x, _ in v)/len(v):+.2f} +- {100*math.sqrt(sum(y*y for _, y in v))/len(v):.2f}" for k, v in sorted(g.items())))
