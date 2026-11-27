# pattern.py: every lost game of the 200 picks in one class, counted per stage (data agent's stage at the end of the game).
# turn = the last board with best depth-6 survival >= 0.9 (turn.py). Classes:
#  T-<chooser>: the turn move is short of the best depth-6 survival by more than 0.02 (the move lost the game locally).
#  E-<chooser>: the turn move is best, but an earlier move in the last 40 was short by more than 0.02 (first such error before the turn).
#  B: no move of the last 40 is short at depth 6 (the board ran out inside the horizon after best moves, or the fall is older than 40 moves).
import collections, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
TAB={'0':'sq8y','1':'uni8q','2':'st11k','3':'uni6x','4':'st13c','5':'st12i','none':'none'}
S=collections.defaultdict(dict); A={}
for l in open('tail_L.s6'):
    p=l.split(); q=[float(x) for x in p[6:10]]; S[p[1]][int(p[2])]=(p[4],q,float(p[11]),int(p[3]))
for l in open('tail_L.adv'):
    p=l.split(); A[(p[1],int(p[2]))]=('no table' if TAB[p[6]]=='none' else TAB[p[6]]+('' if len(p[7])==1 else '+'))
ST={}
for l in open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f11/games11.txt'):
    p=l.split(); ST[f'{p[0]}_{p[1]}']=p[4]
C=collections.Counter(); Cs=collections.defaultdict(collections.Counter); D=[]
for l in open('turns_L.txt'):
    p=l.split(); g,kt=p[0],int(p[1]); st=ST.get(g,'?')
    short=lambda k: S[g][k][1][NAMES.index(S[g][k][0])] < S[g][k][2]-0.02
    if short(kt): c='T-'+A[(g,kt)]
    else:
        er=[k for k in sorted(S[g]) if k<kt and short(k)]
        if er: c='E-'+A[(g,er[-1])]; D.append(kt-er[-1])
        else: c='B'
    C[c]+=1; Cs[st][c]+=1
print('classes (200 lost games):'); [print(f'   {c:14s} {n}') for c,n in C.most_common()]
print('E: moves from the last error to the turn, sorted:', sorted(D))
for st in ('f9','f10','f11','f12'): print(st, dict(Cs[st].most_common()))
