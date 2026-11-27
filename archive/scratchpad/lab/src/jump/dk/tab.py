import sys,re
for f in sys.argv[1:]:
    k=None; tab={}; hz={}
    for l in open(f):
        m=re.match(r'plan (\d+)',l)
        if m: k=int(m.group(1)); continue
        m=re.match(r'\s+(stage \d+|build \d+|end)\b.*?(hazard ([0-9.]+)%)?; decisions cost ([-0-9.]+)',l)
        if m and k: tab.setdefault(m.group(1),{})[k]=float(m.group(4)); hz.setdefault(m.group(1),{})[k]=m.group(3)
    ks=sorted({k for v in tab.values() for k in v})
    print(f); print('seg'.ljust(12),' '.join(f'd{k:<6}' for k in ks), '  hazards')
    for s,v in tab.items():
        if s.startswith('stage') and s in ('stage 4','stage 8'): continue
        print(s.ljust(12),' '.join(f'{v.get(k,0):7.3f}' for k in ks), '  ', ' '.join(str(hz[s].get(k)) for k in ks))
