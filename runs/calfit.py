import numpy as np,sys
d=np.loadtxt(sys.argv[1],usecols=(0,1,3),dtype=np.float64) if False else None
s,v,w=[],[],[]
with open(sys.argv[1]) as f:
    a=np.fromstring(f.read(),sep=' ').reshape(-1,4)
s,v,w=a[:,0],a[:,1],a[:,3]
B=512
out=[]
for lo in range(16384,32768,B):
    m=(s>=lo)&(s<lo+B)
    if m.sum()<2000: continue
    x=v[m]; y=w[m]; mu,sd=x.mean(),x.std()+1e-9; z=(x-mu)/sd
    a_,b_=np.log(y.mean()/(1-y.mean()+1e-9)),0.0
    for _ in range(25):
        p=1/(1+np.exp(-(a_+b_*z))); g0=(y-p).sum(); g1=((y-p)*z).sum()
        h=p*(1-p); H00=h.sum(); H01=(h*z).sum(); H11=(h*z*z).sum(); det=H00*H11-H01*H01
        a_+=(H11*g0-H01*g1)/det; b_+=(-H01*g0+H00*g1)/det
    # AUC
    r=np.argsort(np.argsort(x)); n1=y.sum(); n0=len(y)-n1
    auc=(r[y==1].sum()-n1*(n1-1)/2)/(n1*n0) if n1>0 and n0>0 else float('nan')
    A=a_-b_*mu/sd; Bc=b_/sd
    out.append((lo,A,Bc)); print(lo,int(m.sum()),round(y.mean(),4),'auc',round(auc,3),'A',A,'B',Bc)
np.savetxt(sys.argv[2],np.array(out),fmt='%.9g')
