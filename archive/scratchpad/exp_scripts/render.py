import json,sys
src,dst=sys.argv[1],sys.argv[2]
d=json.load(open(src))
out=[]
for i,x in enumerate(d['blocks']):
    t=x.get('type')
    if t=='heading':
        out.append('\n%s [%d] %s'%('#'*x.get('level',1),i,x.get('text')))
    elif t=='paragraph':
        out.append('[%d] %s'%(i,x.get('text')))
    elif t=='figure':
        bs=x.get('boards') or []
        hs=' '.join((b.get('hex') or '?')+('!' if b.get('flags') else '') for b in bs)
        out.append('[%d] FIG %s: %s'%(i,x.get('caption') or '',hs))
    else:
        out.append('[%d] %s %s'%(i,t,json.dumps(x,ensure_ascii=False)[:300]))
open(dst,'w').write('\n'.join(out))
print(len('\n'.join(out)))
