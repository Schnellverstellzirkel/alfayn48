from oracle import *
import itertools
L='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab'
o=Oracle(f'{L}/s24_7',2,4,7)
def table(reg,tiles,title):
    res=[]
    for f in sorted(set(itertools.permutations(tiles))):
        t=list(reg)+list(f); mv=o.moves(t); best=max(mv,key=lambda k:mv[k][0]) if mv else '-'
        res.append((o.val(t),o.fmt(t),best))
    res.sort(reverse=True)
    print(title)
    for v,s,bm in res: print(f"    {v:.3f}  {s}   best move {bm}")
table([6,5,4,3],[2,1,1,0],'register 64 32 16 8 full; feeder holds a 4 and two 2s (it must deliver an 8 under the 8, at the right end):')
table([6,5,4,3],[2,1,0,0],'same register; feeder holds a 4 and one 2:')
table([6,5,4,3],[2,2,1,0],'same register; feeder holds two 4s and a 2:')
table([6,5,4,0],[3,2,1,0],'register 64 32 16 with its small end open; feeder holds an 8, a 4 and a 2:')
