# checks on positions.jsonl; also adds the structured fields sheet/row/col (parsed from source)
import json, re, sys
from collections import Counter, defaultdict
O='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r4_positions'
recs=[json.loads(l) for l in open(O+'/positions.jsonl')]
for r in recs:
    m=re.match(r'(\S+) frame \(row (\d), col (\d)\)',r['source'])
    r['sheet']=m.group(1); r['row']=int(m.group(2)); r['col']=int(m.group(3))
with open(O+'/positions.jsonl','w') as f:
    for r in recs: f.write(json.dumps(r,ensure_ascii=False)+'\n')
def legal(board):
    g=[[(('X',i,j) if x=='X' else x) for j,x in enumerate(row)] for i,row in enumerate(board)]
    def can_left(rows):
        for row in rows:
            for i in range(3):
                if row[i]==0 and any(x!=0 for x in row[i+1:]): return True
                if row[i]!=0 and row[i]==row[i+1]: return True
        return False
    cols=[[g[r][c] for r in range(4)] for c in range(4)]
    return dict(L=can_left(g),R=can_left([r[::-1] for r in g]),U=can_left(cols),D=can_left([c[::-1] for c in cols]))
fails=defaultdict(list)
xc=defaultdict(Counter)
for r in recs:
    key=f"{r['part']} #{r['frame_index']}"
    b=r['board']
    if len(b)!=4 or any(len(x)!=4 for x in b): fails['board not 4x4'].append(key)
    for x in sum(b,[]):
        if not (x=='X' or (isinstance(x,int) and (x==0 or (x&(x-1))==0 and 2<=x<=32768))): fails['bad cell'].append((key,x))
    xc[r['table']][sum(1 for x in sum(b,[]) if x=='X')]+=1
    if r['kind']!='position': continue
    nums={}
    for k,v in r['moves'].items():
        if v is None: continue
        if '?' in v: fails['has ?'].append(key); continue
        fv=float(v); nums[k]=fv
        if not (0<=fv<=1): fails['value outside [0,1]'].append((key,k,v))
    if nums and nums[r['best']]!=max(nums.values()): fails['best is not the largest'].append(key)
    seq=[nums[k] for k in r['order'] if k in nums]
    if any(seq[i]<seq[i+1] for i in range(len(seq)-1)): fails['not descending on screen'].append(key)
    if sorted(r['order'])!=['D','L','R','U']: fails['labels not a permutation of UDLR'].append(key)
    lg=legal(b)
    mism=[m for m in 'UDLR' if (r['moves'].get(m) is not None)!=lg[m]]
    if mism: fails['value/None does not match legal moves of the board'].append((key,''.join(mism)))
print('entries',len(recs))
print('X count per table',{t:dict(c) for t,c in xc.items()})
for k,v in fails.items(): print('FAIL',k,len(v),v)
if not fails: print('no failures')
# jumps of the best value between consecutive frames of one part
print('jumps above 0.05 between consecutive position frames of one part (best value):')
prev=None
for r in recs:
    if r['kind']!='position': prev=None; continue
    bv=float(r['moves'][r['best']])
    if prev and prev[0]==r['part'] and abs(bv-prev[2])>0.05:
        print(f"  {r['part']} #{prev[1]} -> #{r['frame_index']}: {prev[2]} -> {bv}")
    prev=(r['part'],r['frame_index'],bv)
print('per table and kind',Counter((r['table'],r['kind']) for r in recs))
print('per table and confidence',sorted(Counter((r['table'],r['confidence']) for r in recs if r['kind']=='position').items()))
print('doubtful digits total',sum(len(r.get('doubts',[])) for r in recs),'in',sum(1 for r in recs if r.get('doubts')),'entries')
