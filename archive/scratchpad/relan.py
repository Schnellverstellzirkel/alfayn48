import collections
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ubgeo.py').read().split("S='")[0])
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
def lines_of(cs,d):
    return [[cs[4*i+c] for c in range(4)] for i in range(4)] if d in (0,1) else [[cs[4*r+i] for r in range(4)] for i in range(4)]
def pair10(cs,d):
    for ln in lines_of(cs,d):
        t=[v for v in ln if v]
        if any(t[i]==10 and t[i+1]==10 for i in range(len(t)-1)): return True
    return False
def adj(i,j): return abs(i//4-j//4)+abs(i%4-j%4)==1
def new2048_next_to_old(cs,aft):
    old=[i for i in range(16) if cs[i]==11]
    newc=[j for j in range(16) if aft[j]==11]
    if len(newc)<=len(old): return False
    # a 2048 of the afterstate that is not where an old one sat, next to an old 2048's new place: approximate by adjacency of two 2048s in aft
    return any(adj(i,j) for i in newc for j in newc if i<j)
C=collections.Counter(); G=set(); n=0
for l in open(S+'/rel_30001.log'):
    if not l.startswith('reldump'): continue
    x=l.split(); g=int(x[1]); b=int(x[3],16); mask=int(x[4]); bd=int(x[5]); nd=int(x[6]); cs=cells(b); n+=1
    if not pair10(cs,bd): continue
    C['cond2']+=1; G.add(g)
    legal=[d for d in range(4) if move(cs,d)[0]!=cs]
    played=new2048_next_to_old(cs,move(cs,bd)[0]); C['played makes 2048 next to a 2048']+=played
    alts=[d for d in legal if d!=bd and new2048_next_to_old(cs,move(cs,d)[0])]
    C['another legal move makes it']+=bool(alts); C['another makes it and played does not']+=bool(alts) and not played
print(f'{n} st11j moves in 500 games ({n/500:.1f} a game)')
for k,v in C.items(): print(f'{k}: {v} ({v/500:.3f} a game)')
print('games with condition (2):',len(G))
