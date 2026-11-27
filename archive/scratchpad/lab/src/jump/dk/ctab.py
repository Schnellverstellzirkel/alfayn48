import sys,re
for f in sys.argv[1:]:
    rows={}; base=None
    for l in open(f):
        m=re.match(r'cond base depth \d+: P ([0-9.]+)',l)
        if m: base=float(m.group(1)); continue
        m=re.match(r'cond (\S+) ([drk]\d): P [0-9.]+%, change ([-+0-9.]+) pts, identity ([-+0-9.]+) pts, visits in the class ([0-9.]+)',l)
        if m: rows.setdefault(m.group(1),{})[m.group(2)]=(float(m.group(3)),float(m.group(4)),float(m.group(5)))
    print(f.split('/')[-1], 'base', base)
    for c,v in rows.items():
        print(c.ljust(6), ' '.join(f"{k} {v[k][0]:+8.4f}" for k in sorted(v)), f" visits {list(v.values())[0][2]:.3f}", ' idok' if all(abs(a-b)<2e-4 for a,b,_ in v.values()) else ' ID MISMATCH')
