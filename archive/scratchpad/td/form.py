import struct,sys,glob
def spawn(x,y):
    d=x^y
    if d==0: return False
    c=(d&-d).bit_length()-1; c//=4
    if d & ~(0xF<<(4*c)): return False
    if (x>>(4*c))&15: return False
    return ((y>>(4*c))&15) in (1,2)
for f in sys.argv[1:]:
    d=open(f,'rb').read(8*100000); w=struct.unpack('<%dQ'%(len(d)//8),d)
    # within the first game: share of odd steps (w[k]->w[k+1], k odd) that are spawns, and of even steps
    try: e=w.index(0)
    except ValueError: e=len(w)
    g=w[:e]; so=sum(spawn(g[k],g[k+1]) for k in range(1,len(g)-1,2)); se=sum(spawn(g[k],g[k+1]) for k in range(0,len(g)-1,2))
    print(f.split('/')[-1], 'first game', len(g), 'words; spawn steps at odd k', so, 'of', (len(g)-1)//2, '; at even k', se)
