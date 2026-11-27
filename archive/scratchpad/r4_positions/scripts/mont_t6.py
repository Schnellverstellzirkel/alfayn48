import sys, json
from fr import *
v='T6'; per=15
N=nframes(v)
TXs=[35,87,140,191]; TYs=[45,97,149,200]
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',12)
font2=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',10)
def pal6(a):
    cols=[]
    for r,y in ((0,212),(1,236)):
        for c in range(8):
            x=int(271+c*24.6)
            cols.append(np.median(a[y:y+4,x+2:x+7].reshape(-1,3),axis=0))
    cols[0]=np.array([205.,192.,183.])
    return np.array(cols)
def board6(f):
    a=np.asarray(f).astype(float)
    pal=pal6(a); out=[];dist=[]
    for r in range(4):
        for c in range(4):
            px=np.concatenate([a[TYs[r]+3:TYs[r]+7, TXs[c]+5:TXs[c]+13].reshape(-1,3), a[TYs[r]+38:TYs[r]+42, TXs[c]+5:TXs[c]+13].reshape(-1,3)])
            col=np.median(px,axis=0)
            d=((pal-col)**2).sum(axis=1); o=np.argsort(d)
            out.append(PAL_NAMES[int(o[0])]); dist.append((round(float(d[o[0]])),round(float(d[o[1]]))))
    return out,dist
TW,TH=506,196
B={};weak=[]
for start in range(0,N,per):
    M=Image.new('RGB',(TW*3,TH*5),(255,255,255))
    d=ImageDraw.Draw(M)
    for j,n in enumerate(range(start,min(N,start+per))):
        f=frame(v,n)
        b,dist=board6(f); B[str(n)]=b
        for k,(d1,d2) in enumerate(dist):
            if d1>600 or d2<2.5*d1+200: weak.append((n,k,b[k],d1,d2))
        x0=(j%3)*TW; y0=(j//3)*TH
        d.text((x0+2,y0+1),f'{v} #{n}',fill=(200,0,0),font=font)
        bd=f.crop((31,41,243,251)); bd=bd.resize((136,135),Image.LANCZOS)
        M.paste(bd,(x0,y0+15))
        for r4 in range(4):
            d.text((x0+2,y0+152+r4*11),' '.join(str(x) for x in b[r4*4:r4*4+4]),fill=(0,0,160),font=font2)
        t=f.crop((276,80,366,126))
        t=t.resize((t.width*4,t.height*4),Image.LANCZOS)
        M.paste(t,(x0+142,y0+6))
        d.rectangle((x0,y0,x0+TW-1,y0+TH-1),outline=(180,180,180))
    M.save(f'{O}/crops/n_{v}_{start:03d}.png')
json.dump(B,open(f'{O}/boards_{v}.json','w'))
print('weak colour matches',weak)
# table name constancy
ref=np.asarray(frame(v,5).convert('L').crop((268,28,390,48))).astype(float)
print('name dist',[round(float(np.abs(np.asarray(frame(v,n).convert('L').crop((268,28,390,48))).astype(float)-ref).mean())) for n in range(N)])
