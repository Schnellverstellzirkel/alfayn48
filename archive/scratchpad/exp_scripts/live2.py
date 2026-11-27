import re,json,sys,collections
s=open(sys.argv[1],encoding='utf-8').read()
m=re.search(r"JSON\.parse\(`(.*?)`\)",s,re.S)
d=json.loads(m.group(1))
for g in d:
    a=d[g]; print(g,'n',a['n'],'r32 %.4f'%a['rate32']['value'],'r65 %.4f'%a['rate65']['value'],'stage32 %.4f %d/%d'%(a['stage32']['value'],a['stage32']['passed'],a['stage32']['passed']+a['stage32']['failed']),'mean %.0f'%a['mean']['value'],'passed_survival',a.get('passed_survival'))
a=d['all']; n=a['n']
bs=a['board_sum']
edges=[0,16000,16500,24400,24700,28500,28800,30600,30850,31650,31850,32150,32300,32400,32520,32640,32704,32736,32752,32760,32768,32900,49152,57344,61440,63488,64512,65024,65536,10**9]
cnt=collections.Counter(); prev=n
for sm,frac,alive in bs:
    k=prev-alive; prev=alive
    for i in range(len(edges)-1):
        if edges[i]<=sm<edges[i+1]: cnt[i]+=k
cum=0
for i in range(len(edges)-1):
    cum+=cnt[i]
    print('sum [%6d,%6d): deaths %4d = %.2f%%  cum %.2f%%'%(edges[i],edges[i+1] if edges[i+1]<10**9 else 999999,cnt[i],100*cnt[i]/n,100*cum/n))
print('last entries',bs[-5:])
print('dv keys',list(a['death_values'].keys()))
dv=a['death_values']
for k in dv:
    v=dv[k]; print(k,len(v),v[:12],v[-6:])
