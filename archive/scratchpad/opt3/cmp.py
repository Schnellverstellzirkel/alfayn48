# data agent 2026-11-24: means of exact values from blku probe files on the our32512 boards that every given table values
import sys, numpy as np
M='/mnt/steamlibrary/g2048math'
pool=np.fromfile(M+'/pools/our32512.bin',dtype='<u8'); pool=pool[pool!=0]; won=np.fromfile(M+'/pools/our32512.won',dtype='u1')
assert len(pool)==len(won)
tabs={}
for f in sys.argv[1:]:
    d={}
    for l in open(f): x=l.split(); d[int(x[0],16)]=float(x[1])
    tabs[f.split('probe_')[-1].replace('.txt','')]=d
names=list(tabs)
def show(sel,label):
    idx=[i for i in range(len(pool)) if all(int(pool[i]) in tabs[n] for n in sel)]
    print('%s: %d of %d boards, games won %.4f' % (label,len(idx),len(pool),won[idx].mean()))
    for n in names:
        if all(int(pool[i]) in tabs[n] for i in idx): print('   %-28s mean %.5f' % (n,np.mean([tabs[n][int(pool[i])] for i in idx])))
for n in names: show([n],'held by '+n)
show(names,'held by all')
