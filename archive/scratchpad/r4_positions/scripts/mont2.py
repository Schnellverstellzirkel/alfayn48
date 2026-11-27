import sys, json
from fr import *
v=sys.argv[1]; per=15
N=nframes(v)
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',12)
B=json.load(open(f'{O}/boards_{v}.json'))
TW,TH=520,196
for start in range(0,N,per):
    M=Image.new('RGB',(TW*3,TH*5),(255,255,255))
    d=ImageDraw.Draw(M)
    for j,n in enumerate(range(start,min(N,start+per))):
        f=frame(v,n)
        x0=(j%3)*TW; y0=(j//3)*TH
        d.text((x0+2,y0+1),f'{v} #{n}',fill=(200,0,0),font=font)
        bd=f.crop((10,36,255,252)); bd=bd.resize((122,108),Image.LANCZOS)
        M.paste(bd,(x0,y0+16))
        nm=f.crop((268,28,390,52))
        M.paste(nm,(x0,y0+126))
        b=B[str(n)]
        for r4 in range(4):
            d.text((x0+2,y0+150+r4*11),' '.join(str(x) for x in b[r4*4:r4*4+4]),fill=(0,0,160),font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',10))
        t=f.crop((270,86,366,131))
        t=t.resize((t.width*4,t.height*4),Image.LANCZOS)
        M.paste(t,(x0+128,y0+8))
        d.rectangle((x0,y0,x0+TW-1,y0+TH-1),outline=(180,180,180))
    M.save(f'{O}/crops/n_{v}_{start:03d}.png')
