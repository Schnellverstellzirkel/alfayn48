import numpy as np, subprocess, sys
X=sys.argv[1]; R={}
for a in 'ABC':
    L=[l.split() for l in open(f'{X}/sh{a}.out')]; R[a]=(np.array([int(l[0]) for l in L]),np.array([int(l[-1]) for l in L]))
for a in 'ABC':
    w,f=R[a]; dd=(w==0)&(f<31744); print(f"{a}: {len(w)} games | died before 31744 {100*dd.mean():.2f}% | won {100*w.mean():.2f}%")
for a in 'BC':
    for nm,fn in (('died before 31744',lambda w,f:((w==0)&(f<31744)).astype(float)),('won',lambda w,f:w.astype(float))):
        x=fn(*R[a])-fn(*R['A']); print(f"  {a} - A {nm}: {100*x.mean():+.2f} +- {100*x.std()/np.sqrt(len(x)):.2f} (paired by game)")
    print(subprocess.run(['python3','runs/luckfit.py',f'{X}/sh{a}.out','--pair',f'{X}/shA.out'],capture_output=True,text=True,cwd='/home/amipo/workspace/Glass-of-water/g2048').stdout.strip()[-400:])
