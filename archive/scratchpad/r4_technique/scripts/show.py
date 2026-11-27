import sys,json,re
fn=sys.argv[1]; a=int(sys.argv[2]); b=int(sys.argv[3])
V={0:'.',15:'X'}
def dec(h):
    rows=[]
    for r in range(4):
        cells=[]
        for c in range(4):
            n=int(h[r*4+c],16)
            cells.append('.' if n==0 else ('#' if n==15 else str(1<<n)))
        rows.append(' '.join(cells))
    return rows
for i,line in enumerate(open(fn,encoding='utf-8')):
    if i+1<a or i+1>b: continue
    line=line.rstrip('\n')
    m=re.match(r'\[(\d+)\|(\w+)\] (.*)',line)
    if not m: print(line); continue
    idx,kind,rest=m.groups()
    if kind=='figure':
        try:
            d=json.loads(rest)
        except Exception as e:
            print(f'[{idx}|figure] (unparsed)'); continue
        bs=d.get('boards',[])
        print(f'[{idx}|figure] {d.get("caption","")} ({d.get("image_id")}; {len(bs)} boards; rows visible {[x.get("visible_rows") for x in bs]}; flags {[",".join(x.get("flags",[])) for x in bs]})')
        grids=[dec(x['hex']) for x in bs]
        for r in range(4):
            print('    '+'   |   '.join(g[r] for g in grids))
    else:
        print(f'[{idx}|{kind}] {rest}')
