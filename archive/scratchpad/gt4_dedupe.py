# Replace byte-identical large binary files inside gt4-work by hard links (same disk). The copy under assets/ is the
# master and is never touched. JSON, logs and files under 1 MB are left alone (they may be edited in place).
# Usage: gt4_dedupe.py ROOT [--apply]
import os,sys,hashlib,collections
root=sys.argv[1]; apply='--apply' in sys.argv
SKIP_DIRS={'target','upscale-cache'}; SKIP_EXT={'.json','.jsonl','.log','.txt','.md','.toml','.py','.sh'}
by_size=collections.defaultdict(list)
for r,ds,fs in os.walk(root):
    if r==root: ds[:]=[d for d in ds if d not in SKIP_DIRS]
    for f in fs:
        p=os.path.join(r,f)
        if os.path.islink(p) or os.path.splitext(f)[1].lower() in SKIP_EXT: continue
        st=os.stat(p)
        if st.st_size>=1<<20: by_size[st.st_size].append((p,st.st_ino))
def h(p):
    m=hashlib.blake2b(digest_size=16)
    with open(p,'rb') as f:
        while True:
            b=f.read(1<<22)
            if not b: break
            m.update(b)
    return m.digest()
saved=0; n=0; per=collections.Counter()
for size,items in by_size.items():
    if len({i for _,i in items})<2: continue
    groups=collections.defaultdict(list)
    for p,i in items: groups[h(p)].append((p,i))
    for g in groups.values():
        inos={i for _,i in g}
        if len(inos)<2: continue
        g.sort(key=lambda x:(not os.path.relpath(x[0],root).startswith('assets'+os.sep),x[0]))
        master,mi=g[0]; done={mi}
        for p,i in g[1:]:
            if i in done: continue
            if i not in done and i!=mi:
                # each distinct inode freed once
                if i not in done: saved+=size; done.add(i)
            n+=1; per[os.path.relpath(p,root).split(os.sep)[0]]+=size
            if apply:
                tmp=p+'.dedupe-tmp'; os.link(master,tmp); os.rename(tmp,p)
print(('applied' if apply else 'dry run')+f': {n} files relinked, {saved/1e9:.1f} GB freed')
for k,v in per.most_common(15): print(f'  {k}: {v/1e9:.1f} GB')
