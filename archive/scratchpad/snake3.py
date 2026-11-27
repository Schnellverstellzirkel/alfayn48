# snake3.py: the third row in the squeeze before the 8192: exact value by where the 32 stands (second row 512 256 128 64)
import numpy as np, collections
exec(open('sqmiss.py').read().split("V={}")[0])
V={}
for l in open('sq13_vals.txt'):
    p=l.split(); V[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
b=np.fromfile('sq13_games.bin',dtype=np.uint64); z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1])
def fr2(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==12: return t,s
    return None,None
by=collections.defaultdict(list); born=collections.Counter(); bornreg=collections.defaultdict(list); ex=[]
for s,e in zip(starts,z):
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V: continue
        c0=cells(k); t,q=fr2(c0)
        if t is None or t[0:8]!=[14,12,11,10,9,8,7,6]: continue
        S=sum(1<<x for x in c0 if x); v,m,sy=V[k]
        if t.count(5)==1:
            p=t.index(5); band=(S-24448)//32
            by[(band,'under the 64' if p==11 else ('under the 512' if p==8 else 'elsewhere'))].append(v)
        # the move that makes the 32: where does it land, and what does the table say
        if t.count(5)==0:
            nxt,_=fr2(cells(b[i+1]))
            if nxt is not None and nxt.count(5)==1 and nxt[0:8]==t[0:8]:
                # exact values of the moves, by where the 32 lands
                c=turn(c0,sy); inv=[w for w in range(8) if turn(c,w)==c0][0]; opts={}
                for d in range(4):
                    if m[d]<0: continue
                    a=turn(turn(move(c,d),inv),q)
                    if a.count(5)==1 and a[0:8]==t[0:8]: opts[a.index(5)]=max(opts.get(a.index(5),0),m[d])
                p=nxt.index(5); born[p]+=1
                if 11 in opts and 8 in opts: bornreg['both possible: under the 64 minus under the 512'].append(opts[11]-opts[8]); 
                if 11 in opts and 8 in opts and p==8 and opts[11]-opts[8]>0.02 and len(ex)<4: ex.append((t,opts[11],opts[8]))
print('second row 512 256 128 64, one 32 on the board: exact chance to make the 8192 by where the 32 stands')
for band in range(0,4):
    row=[]
    for pos in ('under the 64','under the 512','elsewhere'):
        v=by.get((band,pos),[]); row.append(f"{pos} {np.mean(v):.4f} ({len(v)} boards)" if v else f"{pos} none")
    print(f"   tile sum {24448+32*band} to {24448+32*band+30}: "+' | '.join(row))
tot=sum(born.values()); print('where the network makes its 32 (row, column):',', '.join(f"({k//4},{k%4}) {100*v/tot:.0f}%" for k,v in born.most_common(6)))
d=bornreg['both possible: under the 64 minus under the 512']; print(f"moves where the 32 can be made under the 64 or under the 512: {len(d)}; exact value under the 64 minus under the 512: mean {np.mean(d):+.4f}, under the 64 better on {100*np.mean(np.array(d)>0.001):.0f}%, worse on {100*np.mean(np.array(d)<-0.001):.0f}%")
for t,a,bv in ex: print('   ',fmt(t),' 32 under the 64: %.3f, under the 512: %.3f'%(a,bv))
