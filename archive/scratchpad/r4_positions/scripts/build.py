# builds positions.jsonl entries for the four parts of the first video from labels_*.txt, boards_*.json, tplcheck.json
import json, sys
from fr import *
from em import load_labels
vs=['t3p1','t3p2','t3p3','t3p4']
PART={'t3p1':'part 1 (2442 start)','t3p2':'part 2 (444 start)','t3p3':'part 3 (4431 start)','t3p4':'part 4 (LL start)'}
tc=json.load(open(f'{O}/tplcheck.json'))
START={'t3p2':'444_2048_0','t3p3':'4431_2048','t3p4':'LL_2048_0','t3p1':'free12w_2048'}
refname=np.asarray(frame('t3p1',1).convert('L').crop((268,28,390,52))).astype(float)
out=[]
for v in vs:
    B=json.load(open(f'{O}/boards_{v}.json'))
    lab=load_labels(v)
    for n in range(nframes(v)):
        sh,r,c=src(v,n)
        b=B[str(n)]
        board=[b[i*4:i*4+4] for i in range(4)]
        nm=np.asarray(frame(v,n).convert('L').crop((268,28,390,52))).astype(float)
        same=np.abs(nm-refname).mean()<25
        rec=dict(source=f'{sh} frame (row {r}, col {c})', video='2048 theoretical optimal formation', part=PART[v], frame_index=n, time_s=None,
                 table=('free12w_2048' if same else START[v] if n==0 else None), board=board)
        if n not in lab:
            rec.update(moves={},order=[],best=None,confidence='high',note='empty start screen, table name read by eye, no values shown' )
            rec['kind']='empty_start_screen'
            out.append(rec); continue
        moves={};order=[];doubts=[];notes=[]
        for li,(mv,val) in enumerate(lab[n]):
            order.append(mv)
            if val=='None': moves[mv]=None; continue
            moves[mv]=val
            for col,ch in enumerate(val):
                o=tc.get(f'{v}|{n}|{li}|{col}')
                if o and o['tpl']!=o['eye']:
                    doubts.append(dict(move=mv,pos=col,eye=o['eye'],template=o['tpl']))
        nums=[(float(x),k) for k,x in moves.items() if x is not None and '?' not in x]
        best=max(nums)[1] if nums else None
        # screen order is descending: the first numeric line is the best
        first=[k for k in order if moves[k] is not None][0]
        best=first
        seq=[float(moves[k]) for k in order if moves[k] is not None and '?' not in moves[k]]
        unsorted=any(seq[i]<seq[i+1] for i in range(len(seq)-1))
        if unsorted: notes.append('values not in descending screen order: at least one digit misread')
        nn=[k for k in order if moves[k] is None]
        if nn: notes.append('shown as None (move not possible): '+','.join(nn))
        if doubts: notes.append('doubtful digits (index in string; my reading / template reading): '+'; '.join(f"{d['move']}[{d['pos']}] {d['eye']}/{d['template']}" for d in doubts))
        conf='high' if not doubts and not unsorted else 'medium' if len(doubts)<=2 and not unsorted else 'low'
        rec.update(moves=moves,order=order,best=best,confidence=conf,doubts=doubts,note=' | '.join(notes))
        rec['kind']='position'
        out.append(rec)
with open(f'{O}/positions.jsonl','w') as f:
    for rec in out:
        if rec.get('time_s') is None: rec.pop('time_s',None)
        f.write(json.dumps(rec,ensure_ascii=False)+'\n')
from collections import Counter
print(len(out), Counter((r['table'],r['kind']) for r in out), Counter(r['confidence'] for r in out if r['kind']=='position'))
for r in out:
    if 'descending' in r['note'] or r['table'] is None: print(r['part'],r['frame_index'],r['table'],r['moves'],r['note'][:90])
