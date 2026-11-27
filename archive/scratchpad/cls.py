import sys
W=H=3
def get(b,i): return (b>>(4*i))&15
def lines(d):
    if d==0: return [[r*W+c for c in range(W)] for r in range(H)]
    if d==1: return [[r*W+c for c in reversed(range(W))] for r in range(H)]
    if d==2: return [[r*W+c for r in range(H)] for c in range(W)]
    return [[r*W+c for r in reversed(range(H))] for c in range(W)]
def mv(b,d):
    out=b
    for cells in lines(d):
        v=[get(b,i) for i in cells if get(b,i)]; res=[]; i=0
        while i<len(v):
            if i+1<len(v) and v[i]==v[i+1]: res.append(v[i]+1); i+=2
            else: res.append(v[i]); i+=1
        for j,c in enumerate(cells):
            x=res[j] if j<len(res) else 0
            out=(out&~(15<<(4*c)))|(x<<(4*c))
    return out
def pos(b,e): return [i for i in range(9) if get(b,i)==e]
def adjpairs(b):
    s=set()
    for i in range(9):
        r,c=divmod(i,3)
        for j in ([i+1] if c<2 else [])+([i+3] if r<2 else []):
            if get(b,i) and get(b,i)==get(b,j): s.add((min(i,j),max(i,j)))
    return s
corn=[0,2,6,8]
def show(b): return " / ".join(" ".join(str(1<<get(b,r*3+c)) if get(b,r*3+c) else "." for c in range(3)) for r in range(3))
tot={}; allc=0; ex={}
top=int(sys.argv[2]) if len(sys.argv)>2 else 8
for ln in open(sys.argv[1]):
    c,m,gap,h,do,dc=ln.split(); c=float(c); b=int(h,16); do=int(do); dc=int(dc)
    M=max(get(b,i) for i in range(9))
    xo=mv(b,do); xc=mv(b,dc)
    big=pos(b,M)[0]; bigafter=[i for i in corn if get(xo,i)>=M]
    brk = big in corn and not bigafter
    sec=[i for i in range(9) if get(b,i)==M-1]; sec_after=[i for i in range(9) if get(xo,i)==M-1]
    edge=lambda i: i!=4
    shift2 = (not brk) and sec and sec_after and set(sec)!=set(sec_after)
    newpair = len(adjpairs(xo)-adjpairs(b))>0 and len(adjpairs(xo))>len(adjpairs(xc))
    k=("break-corner" if brk else "shift-second" if shift2 else "other")+(" +pair" if newpair else "")
    tot[k]=tot.get(k,0)+c; allc+=c; ex.setdefault(k,[]).append((c,b,do,dc))
dn=["left","right","up","down"]
for k,v in sorted(tot.items(),key=lambda x:-x[1]):
    print(f"{k}: {100*v:.6f} points, {100*v/allc:.1f}%")
    for c,b,do,dc in sorted(ex[k],reverse=True)[:top]: print(f"    {100*c:.6f}  {show(b)}  opt {dn[do]} -> {show(mv(b,do))}  lock {dn[dc]} -> {show(mv(b,dc))}")
