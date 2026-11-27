import sys,re,io
# usage: ctx.py PATTERN BEFORE AFTER MAX file...
pat=re.compile(sys.argv[1]); b=int(sys.argv[2]); a=int(sys.argv[3]); mx=int(sys.argv[4])
for fn in sys.argv[5:]:
    try:
        t=open(fn,encoding='utf-8',errors='replace').read()
    except Exception as e:
        print('ERR',fn,e); continue
    n=0; last=-1
    for m in pat.finditer(t):
        if m.start()<last: continue
        s=max(0,m.start()-b); e=min(len(t),m.end()+a)
        print('@@',fn.split('/')[-1],m.start(),':',t[s:e].replace('\n','\\n'))
        last=e; n+=1
        if n>=mx: break
