from oracle import *
import collections
L='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab'
CORN=(0,2,6,8)
for name,pref,mv in (('four moves','LURD','LRUD'),('three moves (left, right, up)','LUR','LRU')):
    o=Oracle(f'{L}/s33_8_{4 if len(mv)==4 else 3}',3,3,8,moves=mv); rng=random.Random(2)
    use=collections.Counter(); tot=0; corner=0; big=0; leave=0; ret=0; wins=0; N=1500; games_leave=0; usebyfill=collections.defaultdict(collections.Counter); ex=[]
    for g in range(N):
        won,hist,last=o.play(rng,pref=pref); wins+=won; left=False; prev=None
        for t,d in hist:
            use[d]+=1; tot+=1; usebyfill[sum(1 for v in t if v)][d]+=1
            m=max(t)
            if m>=5:
                big+=1; p=t.index(m); inc=p in CORN and t.count(m)==1; corner+=inc
                if prev is True and not inc and t.count(m)==1:
                    leave+=1; left=True
                    if len(ex)<3: ex.append((o.fmt(hist[hist.index((t,d))-1][0]) if (t,d) in hist and hist.index((t,d))>0 else '', o.fmt(t)))
                prev=inc if t.count(m)==1 else prev
        games_leave+=left
    print(f"3 by 3, build the 256, {name}: won {100*wins/N:.1f}% | moves: "+', '.join(f"{k} {100*v/tot:.1f}%" for k,v in sorted(use.items(),key=lambda x:-x[1])))
    print(f"   the largest tile (32 or more) stands alone in a corner on {100*corner/big:.1f}% of the moves; it leaves its corner {leave} times in {N} games ({games_leave} games)")
    if len(mv)==4:
        print('   share of the least used move by number of tiles on the board:',', '.join(f"{k} tiles: {100*min(c.values())/sum(c.values()) if len(c)==4 else 0:.1f}%" for k,c in sorted(usebyfill.items()) if sum(c.values())>500))
        for a,bb in ex: print('      before:',a,'  after:',bb)
