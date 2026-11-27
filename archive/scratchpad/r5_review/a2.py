# layer profile of the real envelope file: states, mass, perplexity, counts above higher thresholds
import numpy as np, os, sys
F='/mnt/steamlibrary/g2048math/tb/tmp_env_c9_0.bin'
dt=np.dtype([('b','<u8'),('m','<f4')])
sz=os.path.getsize(F); off=0; rows=[]
thr=[1e-9,3e-9,1e-8,3e-8,1e-7,1e-6,1e-5]
f=open(F,'rb')
tot=np.zeros(len(thr)); 
while off<sz:
    f.seek(off); h=np.frombuffer(f.read(8),dtype='<u4'); i,n=int(h[0]),int(h[1])
    a=np.frombuffer(f.read(12*n),dtype=dt); off+=8+12*n
    m=a['m'].astype(np.float64); M=m.sum()
    p=m/M if M>0 else m; perp=float(np.exp(-(p[p>0]*np.log(p[p>0])).sum())) if M>0 else 0
    cnt=[int((m>=t).sum()) for t in thr]; ms=[float(m[m>=t].sum()) for t in thr]
    tot+=np.array(cnt)
    rows.append((i,32276+2*i,n,M,perp,cnt,ms))
print('layers',len(rows),'states',sum(r[2] for r in rows))
print('layer  tilesum   states   kept mass  perplexity  n>=1e-8  n>=1e-7  n>=1e-6 | mass share of states >=1e-8, >=1e-7, >=1e-6')
for r in rows:
    if r[0]%16==0 or r[0]==len(rows)-1:
        print('%4d  %6d  %8d  %.4f  %10.0f  %8d %8d %8d | %.3f %.3f %.3f'%(r[0],r[1],r[2],r[3],r[4],r[5][2],r[5][4],r[5][5], r[6][2]/max(r[3],1e-30), r[6][4]/max(r[3],1e-30), r[6][5]/max(r[3],1e-30)))
print('total states above threshold (static count inside the 1e-9 envelope):')
for t,c in zip(thr,tot): print('  %.0e  %d'%(t,c))
# sums by band
import collections
for lo,hi in [(32276,32512),(32512,32768),(32768,33100)]:
    rr=[r for r in rows if lo<=r[1]<hi]
    print('band',lo,hi,'layers',len(rr),'states',sum(r[2] for r in rr),'max layer',max(r[2] for r in rr),'mean perplexity',np.mean([r[4] for r in rr]))
