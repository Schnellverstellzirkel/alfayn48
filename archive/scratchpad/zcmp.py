# zcmp.py T LEVELS...: longer squeeze table against the current one, seeds 51 to 56 (files zTnew_sNN.out, zTold_sNN.out)
import sys, glob, numpy as np
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
t=sys.argv[1]; lv=[int(x) for x in sys.argv[2:]]; A=[]; B=[]
for sd in range(51,57):
    try:
        a=np.loadtxt(f'{S}/z{t}new_s{sd}.out',ndmin=2); b=np.loadtxt(f'{S}/z{t}old_s{sd}.out',ndmin=2)
    except Exception: continue
    if len(a)!=len(b) or len(a)<1900: continue
    A.append(a); B.append(b)
if not A: print('table before',t,': no complete seed yet'); sys.exit()
A=np.vstack(A); B=np.vstack(B); n=len(A); wa=A[:,0]>0; wb=B[:,0]>0; print(f"z{t}: {len(A)//1900} seeds, {n} paired games, longer table against the current one")
for nm,x,y in [(f"reach {s}",wa|(A[:,-1]>=s),wb|(B[:,-1]>=s)) for s in lv]+[('make the 32768',wa,wb)]:
    d=x.astype(float)-y; print(f"  {nm:16s} {100*x.mean():6.2f}% against {100*y.mean():6.2f}%, paired {100*d.mean():+.2f} +- {100*d.std(ddof=1)/np.sqrt(n):.2f} ({int((d>0).sum())} gained, {int((d<0).sum())} lost)")
