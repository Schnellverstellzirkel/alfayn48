import json
from fr import *
v='T6'
TXs=[35,87,140,191]; TYs=[45,97,149,200]
def pal6(a):
    cols=[]
    for r,y in ((0,212),(1,236)):
        for c in range(8):
            x=int(271+c*24.6)
            cols.append(np.median(a[y:y+4,x+2:x+7].reshape(-1,3),axis=0))
    cols[0]=np.array([205.,192.,183.])
    return np.array(cols)
def weak_cells(f):
    a=np.asarray(f).astype(float); pal=pal6(a); w=[]
    for r in range(4):
        for c in range(4):
            px=np.concatenate([a[TYs[r]+3:TYs[r]+7, TXs[c]+5:TXs[c]+13].reshape(-1,3), a[TYs[r]+38:TYs[r]+42, TXs[c]+5:TXs[c]+13].reshape(-1,3)])
            # also compare the top and bottom samples: a moving tile gives two different colours
            top=np.median(a[TYs[r]+3:TYs[r]+7, TXs[c]+5:TXs[c]+13].reshape(-1,3),axis=0); bot=np.median(a[TYs[r]+38:TYs[r]+42, TXs[c]+5:TXs[c]+13].reshape(-1,3),axis=0)
            lef=np.median(a[TYs[r]+20:TYs[r]+26, TXs[c]+2:TXs[c]+5].reshape(-1,3),axis=0); rig=np.median(a[TYs[r]+20:TYs[r]+26, TXs[c]+43:TXs[c]+46].reshape(-1,3),axis=0)
            col=np.median(px,axis=0); d=np.sort(((pal-col)**2).sum(axis=1))
            spread=((top-bot)**2).sum()
            if d[0]>900 or spread>1500: w.append((r,c))
    return w
B=json.load(open(f'{O}/boards_{v}.json'))
L=json.load(open(f'{O}/t6_labels.json'))
tc=json.load(open(f'{O}/tplcheck_T6.json'))
vals={}
for ln in open(f'{O}/values_T6.txt'):
    p=[x.strip() for x in ln.split('|')]; vals[int(p[0])]=p[1:]
out=[]
for n in range(nframes(v)):
    sh,r,c=src(v,n); b=B[str(n)]
    rec=dict(source=f'{sh} frame (row {r}, col {c})', video='T6 (free12w_4096 game)', part='T6', frame_index=n, table='free12w_4096', board=[b[i*4:i*4+4] for i in range(4)])
    wk=weak_cells(frame(v,n))
    if n not in vals:
        rec.update(moves={},order=[],best=None,confidence='low',doubts=[],note='no values readable on this frame (loading text or empty result box)',kind='no_values_shown'); out.append(rec); continue
    labs=L[str(n)]['labels']; moves={};order=[];doubts=[];notes=[]
    for li,(mv,val) in enumerate(zip(labs,vals[n])):
        order.append(mv); moves[mv]=None if val=='None' else val
        if val!='None':
            for col,ch in enumerate(val):
                o=tc.get(f'{v}|{n}|{li}|{col}')
                if o and o['tpl']!=o['eye']: doubts.append(dict(move=mv,pos=col,eye=o['eye'],template=o['tpl']))
    seq=[float(moves[k]) for k in order if moves[k] is not None and '?' not in moves[k]]
    unread=any(moves[k] is not None and '?' in moves[k] for k in order)
    unsorted=any(seq[i]<seq[i+1] for i in range(len(seq)-1))
    notes.append('large tiles are shown with their numbers on this screen (no masked blocks); move labels (Chinese characters) assigned by template matching, not read one by one')
    if not L[str(n)]['legal_ok']: notes.append(f"moves shown with a value do not match the legal moves of the board as read ({L[str(n)]['legal']}): frame probably caught during a move animation, board and values may not belong together")
    if wk: notes.append('cells with mixed colours (tile in motion or uncertain colour match), (row,col): '+','.join(f'({a},{b_})' for a,b_ in wk))
    if unsorted: notes.append('values not in descending screen order: at least one digit misread')
    nn=[k for k in order if moves[k] is None]
    if nn: notes.append('shown as None: '+','.join(nn))
    if doubts: notes.append('doubtful digits (index in string; my reading / template reading): '+'; '.join(f"{d['move']}[{d['pos']}] {d['eye']}/{d['template']}" for d in doubts))
    if unread: notes.append('a digit written ? could not be read (the order on screen allows several digits)')
    conf='low' if (not L[str(n)]['legal_ok'] or wk or unsorted or unread or len(doubts)>2) else 'medium'
    rec.update(moves=moves,order=order,best=order[0],confidence=conf,doubts=doubts,note=' | '.join(notes),kind='position')
    out.append(rec)
# append to positions.jsonl (replace earlier T6 lines if any)
keep=[l for l in open(f'{O}/positions.jsonl') if '"part": "T6"' not in l]
with open(f'{O}/positions.jsonl','w') as f:
    f.writelines(keep)
    for rec in out: f.write(json.dumps(rec,ensure_ascii=False)+'\n')
from collections import Counter
print(len(out),Counter(r['confidence'] for r in out if r['kind']=='position'),Counter(r['kind'] for r in out))
