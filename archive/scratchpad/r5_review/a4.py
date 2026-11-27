import numpy as np
v=np.fromfile('/mnt/steamlibrary/g2048math/tb/tmp_one512.val',dtype='<f4'); print(len(v))
sizes=[1,10,55,210,625]; o=0
for h,s in enumerate(sizes):
    x=v[o:o+s]; o+=s
    print('layer',h,'n',s,'min %.4f mean %.4f max %.4f'%(x.min(),x.mean(),x.max()), np.round(x[:12],4) if h<3 else '')
