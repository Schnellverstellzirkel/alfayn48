import collections
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ubgeo.py').read().split("S='")[0])
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
C=collections.Counter(); out=open(S+'/offalt.txt','w')
for x in (l.split() for l in open(S+'/offv_ev.txt')):
    ts=int(x[6]); band='pre' if ts<32700 else 'casc' if ts<32768 else 'post'
    if band=='post': continue
    cs=cells(int(x[2],16)); legal=[d for d in range(4) if move(cs,d)[0]!=cs]
    keep=[d for d in legal if norm(move(cs,d)[0]) is not None]
    C[band,'n']+=1; C[band,'win']+=int(x[5]); C[band,'alt']+=len(keep)>0; C[band,'win_alt']+=int(x[5]) if keep else 0
    if keep: out.write(' '.join(x)+' '+''.join('LRUD'[d] for d in keep)+'\n')
for b in ['pre','casc']:
    n=C[b,'n']; a=C[b,'alt']; print(b,'events',n,'win %.2f'%(C[b,'win']/n),'| with a legal corner-keeping move',a,'win of those %.2f'%(C[b,'win_alt']/max(a,1)))
