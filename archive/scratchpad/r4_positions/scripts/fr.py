import sys, json, os
from PIL import Image, ImageDraw, ImageFont
import numpy as np
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
O=S+'/r4_positions'
_cache={}
def sheet(v,k):
    key=(v,k)
    if key not in _cache:
        _cache[key]=Image.open(f'{S}/web2/vs_{v}_{k}.jpg').convert('RGB')
    return _cache[key]
def frame(v,n):
    k=n//100; m=n%100
    im=sheet(v,k)
    x=(m%10)*480; y=(m//10)*270
    return im.crop((x,y,x+480,y+270))
def nframes(v):
    # count non-black frames
    n=0
    k=0
    while os.path.exists(f'{S}/web2/vs_{v}_{k}.jpg'):
        for m in range(100):
            a=np.asarray(frame(v,k*100+m))
            if a.mean()>8: n=k*100+m+1
        k+=1
    return n
TX=[17,77,136,196]; TY=[42,95,148,201]
PAL_NAMES=[0,2,4,8,16,32,64,128,256,512,1024,2048,4096,8192,16384,32768]
def palette(f):
    a=np.asarray(f).astype(float)
    cols=[]
    for r in range(2):
        for c in range(8):
            x0=272+c*25.3; y0=207+r*23 if r==0 else 230
            px=a[int(y0+2):int(y0+6), int(x0+3):int(x0+9)].reshape(-1,3)
            cols.append(np.median(px,axis=0))
    return np.array(cols)
def cellcols(f):
    a=np.asarray(f).astype(float)
    out=[]
    for r in range(4):
        for c in range(4):
            x0=TX[c]; y0=TY[r]
            px=np.concatenate([a[y0+3:y0+8, x0+4:x0+12].reshape(-1,3), a[y0+38:y0+43, x0+4:x0+12].reshape(-1,3)])
            out.append(np.median(px,axis=0))
    return np.array(out)
def src(v,n):
    return f'sheet_{v}_{n//9:02d}.png', (n%9)//3, n%3
