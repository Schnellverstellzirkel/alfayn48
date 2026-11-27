import sys
from fr import *
v=sys.argv[1]; per=int(sys.argv[2]) if len(sys.argv)>2 else 10
N=nframes(v)
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',14)
def board(f,pal):
    cc=cellcols(f)
    a=np.asarray(f).astype(int)
    out=[]
    for k,c in enumerate(cc):
        d=((pal-c)**2).sum(axis=1)
        i=int(d.argmin())
        val=PAL_NAMES[i] if d[i]<1500 else -1
        r,cx=divmod(k,4)
        cen=a[TY[r]+14:TY[r]+33, TX[cx]+8:TX[cx]+46]
        white=((cen.min(axis=2)>200).mean())
        if val==32768: val='X' if white<0.02 else '32768?'
        elif val==0 and white>0.9: val=0
        out.append(val)
    return out
TW,TH=880,318
boards={}
for start in range(0,N,per):
    M=Image.new('RGB',(TW*2,TH*((per+1)//2)),(255,255,255))
    d=ImageDraw.Draw(M)
    for j,n in enumerate(range(start,min(N,start+per))):
        f=frame(v,n)
        pal=palette(f)
        b=board(f,pal); boards[n]=b
        x0=(j%2)*TW; y0=(j//2)*TH
        sh,r,c=src(v,n)
        d.text((x0+2,y0+1),f'{v} #{n}  ({r},{c})',fill=(200,0,0),font=font)
        bd=f.crop((10,36,255,252)); bd=bd.resize((184,162),Image.LANCZOS)
        M.paste(bd,(x0,y0+20))
        nm=f.crop((268,28,400,52)); nm=nm.resize((nm.width*3//2,nm.height*3//2),Image.LANCZOS)
        M.paste(nm.crop((0,0,184,36)),(x0+2,y0+186))
        for r4 in range(4):
            d.text((x0+2,y0+226+r4*16),' '.join(str(x) for x in b[r4*4:r4*4+4]),fill=(0,0,160),font=font)
        t=f.crop((268,86,366,131))
        t=t.resize((t.width*7,t.height*7),Image.LANCZOS)
        M.paste(t,(x0+190,y0+2))
        d.rectangle((x0,y0,x0+TW-1,y0+TH-1),outline=(180,180,180))
    M.save(f'{O}/crops/m_{v}_{start:03d}.png')
import json
json.dump({str(n):boards[n] for n in boards}, open(f'{O}/boards_{v}.json','w'))
with open(f'{O}/boards_{v}.txt','w') as fo:
    for n in sorted(boards):
        b=boards[n]
        fo.write(f'{n}: '+' / '.join(' '.join(str(x) for x in b[r*4:r*4+4]) for r in range(4))+'\n')
