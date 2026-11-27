# gclass.py: which moves of large tiles carry the value in the rung of the 128. Start from "top row fixed, second row slides"
# and add one class of real arrangements at a time; also remove one class at a time from the full list.
import sys; sys.argv=['x','7']
exec(open('realrung3.py').read().split("slides=[]")[0])
import collections
slides=[]
for off in range(0,4-k2+1): slides.append([14,13,12,11]+[0]*off+stdrow[:k2]+[0]*(4-k2-off)+[0]*8)
A=load('uni8a')
def cls(c):
    t,_=frame(c)
    if t is None:
        return 'the 16384 or the 8192 off the top corner pair'
    off=[v for v,i in ((14,0),(13,1),(12,2),(11,3)) if t[i]!=v]
    r2=[v for v in t[4:8] if v>G]; low=[v for v in (10,9,8) if v not in t[4:8]]
    name=[]
    if 12 in off: name.append('4096 off the top row')
    if 11 in off: name.append('2048 off the top row')
    if low: name.append('+'.join(str(1<<v) for v in low)+' off the second row')
    if not name:
        name.append('second row out of order' if r2!=sorted(r2,reverse=True) else 'standard or slid')
    return ', '.join(name)
C=collections.defaultdict(list)
for c in A: C[cls(c)].append(c)
print('classes of arrangements in our own play:')
for k,v in sorted(C.items(),key=lambda x:-len(x[1])): print(f"   {len(v):3d}  {k:60s} e.g. {fmt(frame(v[0])[0] if frame(v[0])[0] else v[0]).replace('#','W')}")
base=run('base: top row fixed, second row slides',slides)
full=run('every arrangement of our own play',A)
for k,v in sorted(C.items(),key=lambda x:-len(x[1])):
    if k=='standard or slid': continue
    run('base + '+k,slides+v)
for k,v in sorted(C.items(),key=lambda x:-len(x[1])):
    if k=='standard or slid': continue
    run('all without '+k,[c for c in A if cls(c)!=k])
