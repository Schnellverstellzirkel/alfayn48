#!/usr/bin/env python3
# runs/ensemble.py A B OUT DUMP_A DUMP_B [WEIGHT_B]: mean of two 8x6 networks as one weights file (2026-11-14, idea 10).
# The value is a sum of 64 lookups, so it is linear in the tables: the tables of OUT are (1-w) A + w (B - off/64)/c,
# with B brought to A's scale per band (tables 7, 8, 9) by c = sd(B)/sd(A) and off = mean(B) - c mean(A) on the boards
# of the two `envfwd dump` files (same trace). Tables 1 and 10 are A's. Only the tables a pool at 31744 reads are
# written (the file is sparse): play it with G2048_LOADFROM=31744 or runs/rungdepth.sh on an arrival pool.
import numpy as np, sys
A,B,OUT,DA,DB=sys.argv[1:6]; w=float(sys.argv[6]) if len(sys.argv)>6 else 0.5
T=1<<27; a=np.memmap(A,dtype=np.float32,mode='r'); b=np.memmap(B,dtype=np.float32,mode='r')
o=np.memmap(OUT,dtype=np.float32,mode='w+',shape=(11*T,))
da=np.loadtxt(DA); db=np.loadtxt(DB); assert (da[:,0]==db[:,0]).all()
for t in (1,10): o[t*T:(t+1)*T]=a[t*T:(t+1)*T]
for lo,hi,t in ((31744,32256,7),(32256,32512,8),(32512,32768,9)):
    k=(da[:,0]>=lo)&(da[:,0]<hi); x=da[k,1]; y=db[k,1]; c=y.std()/x.std(); off=y.mean()-c*x.mean()
    o[t*T:(t+1)*T]=(1-w)*a[t*T:(t+1)*T]+w*(b[t*T:(t+1)*T]-np.float32(off/64))/np.float32(c)
    print(f'table {t}: scale {c:.3f}, offset {off:.0f}')
o.flush()
