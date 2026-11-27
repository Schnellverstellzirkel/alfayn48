import re,json,sys
s=open(sys.argv[1],encoding='utf-8').read()
m=re.search(r"JSON\.parse\(`(.*?)`\)",s,re.S)
d=json.loads(m.group(1))
print(list(d.keys()))
a=d['all']
print({k:(v if not isinstance(v,list) or len(v)<12 else 'list%d'%len(v)) for k,v in a.items()})
st=a['steps']
n=a['n']
# deaths by step band; sum ~ 2.2*steps
bands=[(0,3600,'before 8192 (sum<7.9k)'),(3600,7300,'8192 to just before 16384'),(7300,7600,'around making 16384 (sum 16.1k-16.7k)'),(7600,11170,'16k +0..+8k being built (sum<24576)'),(11170,13033,'16k+8k, building 4k (sum<28672)'),(13033,13964,'16k+8k+4k, building 2k (sum<30720)'),(13964,14429,'+2k, building 1k (sum<31744)'),(14429,14662,'+1k, building 512 (sum<32256)'),(14662,14950,'+512.. final merges (sum<32890)'),(14950,10**9,'after 32768')]
prev=n
import collections
dead=collections.OrderedDict((b[2],0) for b in bands)
for step,frac,alive in st:
    k=prev-alive
    if k>0:
        for lo,hi,name in bands:
            if lo<=step<hi: dead[name]+=k
    prev=alive
tot=0
for k,v in dead.items():
    tot+=v
    print('%-55s deaths %4d  %.2f%% of games  cum %.2f%%'%(k,v,100*v/n,100*tot/n))
# finer: histogram of death steps below 15000 per 250 steps
prev=n; h=collections.Counter()
for step,frac,alive in st:
    k=prev-alive
    if k>0 and step<15200: h[step//250*250]+=k
    prev=alive
print(sorted(h.items()))
for k in a:
    if k not in('steps',): 
        v=a[k]
        if isinstance(v,list) and len(v)>=12: print(k, v[:40])
print([k for k in d])
