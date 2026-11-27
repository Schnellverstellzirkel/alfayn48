import collections
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_plan/'
meta=[l.split() for l in open(D+'meta.txt')]
for PW in ('0.78','0'):
    try: v={int(a):float(b) for a,b in (l.split() for l in open(D+f's8_{PW}.txt'))}
    except FileNotFoundError: continue
    acc=collections.defaultdict(lambda:[0.0,0.0,0])
    for k,name,p in meta:
        k=int(k); p=float(p); a=acc[name]; a[1]+=p
        if k in v: a[0]+=p*v[k]; a[2]+=1
    print(f"W = {PW}: " + ", ".join(f"{n} {a[0]/a[1]:.4f} ({a[2]} of 18 start boards in the frame)" for n,a in acc.items()))
