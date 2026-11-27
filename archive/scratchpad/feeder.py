# feeder.py TRACE NAME: in the standard arrangement, where the largest tile of the two lower rows sits (column 0 = under the 1024, column 3 = right end)
import numpy as np, sys, collections
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/technique.py').read().split("NAME='LRUD'")[0].replace("b=np.fromfile(sys.argv[1],dtype=np.uint64); name=sys.argv[2]; maxg=int(sys.argv[3]) if len(sys.argv)>3 else 1500","b=np.fromfile(sys.argv[1],dtype=np.uint64); name=sys.argv[2]; maxg=1500"))
R=collections.defaultdict(lambda: collections.Counter()); games=0
for s,e in zip(starts,ends):
    if games>=maxg: break
    games+=1
    for i in range(int(s),int(e)):
        c0=cells(b[i]); fr=frame(c0)
        if fr is None: continue
        c=turn(c0,fr); rung=building(c)
        if c[0:4]!=[14,13,12,11] or c[4]!=10 or rung not in (9,8,7): continue
        if rung<=8 and c[5]!=9: continue
        if rung<=7 and c[6]!=8: continue
        low=[(c[j],j) for j in range(8,16) if c[j]]
        if not low: continue
        w=max(v for v,_ in low); cols=[j%4 for v,j in low if v==w]; rows=[j//4 for v,j in low if v==w]
        r=R[rung]; r['n']+=1; r['col%d'%cols[0]]+=1; r['row%d'%rows[0]]+=1
        # the waiting tiles of the second row: are they in decreasing order left to right
        wait=[c[j] for j in range(5,8) if c[j] and c[j]<rung+1]
        r['second row cells filled']+=sum(1 for j in range(5,8) if c[j])
        # smallest waiting tile of row 2 and whether the feeder is under it
        tail=[(c[j],j) for j in range(4,8) if c[j]]
        tj=min(tail)[1]
        if c[tj+4]==w: r['feeder directly under the smallest tile of the second row']+=1
        r['feeder value below the smallest tile of row 2']+= int(w<min(tail)[0])
print(f"=== {name}")
for rung in (9,8,7):
    r=R[rung]; n=max(r['n'],1)
    print(f"-- building the {1<<rung}, {r['n']} standard boards: largest tile of the lower rows sits in column 0: {100*r['col0']/n:.0f}%, 1: {100*r['col1']/n:.0f}%, 2: {100*r['col2']/n:.0f}%, 3: {100*r['col3']/n:.0f}%; in the third row {100*r['row2']/n:.0f}%; directly under the smallest tile of the second row {100*r['feeder directly under the smallest tile of the second row']/n:.0f}%")
