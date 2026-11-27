# wide frames for the 128 step: tops = row (14 13 12 11 in row 0) and block (14 13 / 12 11 in the corner); tail 10, 9, 8 (and 7)
# on any path of adjacent free cells, plus the PDF placements of macroxue (tail tiles one cell apart in a column or row).
import sys, itertools
def adj(a,b): return abs(a//4-b//4)+abs(a%4-b%4)==1
def near(a,b): return abs(a//4-b//4)+abs(a%4-b%4)<=2
tops={'row':{0:14,1:13,2:12,3:11}, 'block':{0:14,1:13,4:12,5:11}}
def plac(tail, rule):
    out=set()
    for tn,top in tops.items():
        free=[c for c in range(16) if c not in top]
        for cells in itertools.permutations(free,len(tail)):
            ok=all(rule(cells[i],cells[i+1]) for i in range(len(cells)-1))
            if not ok: continue
            m=dict(top); m.update({c:t for c,t in zip(cells,tail)})
            out.add(sum(v<<(4*c) for c,v in m.items()))
    return sorted(out)
for name,tail,rule in (('w8',[10,9,8],adj),('w7',[10,9,8,7],adj),('n8',[10,9,8],near)):
    p=plac(tail,rule); print(name,len(p))
    chain=[14,13,12,11]+tail
    with open(f'/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_wide/{name}.txt','w') as f:
        f.write('7\n'+' '.join(map(str,chain))+'\n'+''.join(f'1 {x:016x}\n' for x in p))
