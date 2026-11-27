# mkfv1.py: fallback for the split-game study (freesolve2 from one root leaves 99.9% of the mass under the floor at 2^-20): paired live
# value of the two parting moves with our player (fv.sh layout: j set game won left sum empty board played alt cls freegain;
# played = our afterstate, alt = the record's), K copies each. cls = who won the split game (rec / ours).
import numpy as np
K=512; B=[]
for l in open('boards.txt'):
    f=l.split(); j,sw,rw,ds,s,b=f[:6]; mv=f[6:]
    ours=[mv[i+1] for i in range(0,len(mv),4) if mv[i+2]=='ours'][0]; rec=[mv[i+1] for i in range(0,len(mv),4) if mv[i+2]=='rec'][0]
    om=[mv[i] for i in range(0,len(mv),4) if mv[i+2]=='ours'][0]; rm=[mv[i] for i in range(0,len(mv),4) if mv[i+2]=='rec'][0]
    e=sum(1 for c in range(16) if (int(b,16)>>(4*c))&15==0)
    B.append([j,'split',f'ds{ds}_{om}{rm}',sw,9,s,e,b,ours,rec,'rec' if rw=='1' else 'ours',0])
with open('fv1/boards.txt','w') as f:
    for b in B: f.write(' '.join(map(str,b))+'\n')
np.repeat(np.array([int(b[9],16) for b in B],dtype='<u8'),K).tofile('fv1/pool_alt.bin')
np.repeat(np.array([int(b[8],16) for b in B],dtype='<u8'),K).tofile('fv1/pool_played.bin')
print(len(B),'boards, K',K)
