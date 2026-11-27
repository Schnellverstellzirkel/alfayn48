import numpy as np
v={}; exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/vec.py').read(), v); SNAKE=v['SNAKE']
RC=np.array([[i//4,i%4] for i in range(16)])
def feed(F):
    """distance from the snake slot to the largest tile off the chain (the feed); needs F from frame()"""
    O=F['O']; L=F['L']; N=len(O)
    pos=np.arange(16)[None,:]; off=pos>=L[:,None]          # snake positions off the chain
    vals=np.where(off,O,-1); k=vals.argmax(1); fv=vals[np.arange(N),k]
    slot=SNAKE[np.minimum(L,15)]; fc=SNAKE[k]
    dist=np.abs(RC[slot]-RC[fc]).sum(1)
    return fv, dist, k-L        # feed value, Manhattan distance to the slot, snake steps from the slot
