import itertools, sys
def sidx(cell): r,c=divmod(cell,4); return 4*r+(c if r%2==0 else 3-c)
snake=sorted(range(16), key=sidx)        # cells in snake order
def lines(d):   # for direction d, the 4 lines as lists of cells, front (where tiles go) first
    L=[]
    for i in range(4):
        if d==0: L.append([4*i+c for c in range(4)])          # left
        if d==1: L.append([4*i+3-c for c in range(4)])        # right
        if d==2: L.append([4*r+i for r in range(4)])          # up
        if d==3: L.append([4*(3-r)+i for r in range(4)])      # down
    return L
def outcomes(layout):
    """all block layouts (tuples in identity order) one move can give, over all region contents"""
    where={c:i for i,c in enumerate(layout)}; res=set()
    for d in range(4):
        per=[]
        for ln in lines(d):
            # segments of non-block cells between blocks, front first
            opts=[{}]
            pos=0; seg=0; items=[]
            for c in ln:
                if c in where: items.append(('B',where[c],seg)); seg=0
                else: seg+=1
            # enumerate tile counts per segment before each block
            choices=[range(s+1) for (_,_,s) in items]
            outs=set()
            for ch in itertools.product(*choices):
                p=0; o=[]
                for (kind,idn,s),t in zip(items,ch):
                    p+=t; o.append((idn,ln[p])); p+=1
                outs.add(tuple(o))
            per.append(outs)
        for combo in itertools.product(*per):
            new=list(layout)
            for o in combo:
                for idn,cell in o: new[idn]=cell
            res.add(tuple(new))
    return res
def ordered(l): return all(sidx(l[i])<sidx(l[i+1]) for i in range(len(l)-1))
for k in (5,6,7,8,9):
    start=tuple(snake[:k]); seen={start}; todo=[start]
    while todo:
        l=todo.pop()
        for n in outcomes(l):
            if ordered(n) and n not in seen: seen.add(n); todo.append(n)
    print('k =',k,'| ordered layouts reachable from the snake start:',len(seen),'of',__import__('math').comb(16,k))
