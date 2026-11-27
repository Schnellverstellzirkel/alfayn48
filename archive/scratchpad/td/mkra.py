import numpy as np, sys
a=np.fromfile(sys.argv[1],dtype='<f4'); f=open(sys.argv[2],'wb'); a.tofile(f); z=np.zeros(1<<24,dtype=np.float32)
for k in range(9): z.tofile(f)
f.close(); print('%.0f MB'%((len(a)+9*(1<<24))*4/1e6))
