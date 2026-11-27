# units.py: the technique units of the last stage. One unit = "build the tile 2^G in its place", everything smaller free,
# the large tiles standing in LAYOUTS (they may pass from one layout to another), win only when the board matches HOME.
# Writes a move table per unit to $M/blk/uG and a line per unit to units.out.
from lab import *
import sys
M='/mnt/steamlibrary/g2048math/blk'
def lay(s): t=s.replace('/',' ').split(); t=t+['.']*(16-len(t)); return [0 if x=='.' else int(x) for x in t]
def hexpat(s): c=lay(s); return '%x'%sum(v<<(4*i) for i,v in enumerate(c))
T='14 13 12 11'
UNITS={
 8:([T+' / 10 9 . .',T+' / . 10 9 .',T+' / . . 10 9'],[T+' / 10 9 8 .',T+' / . 10 9 8'],192),
 7:([T+' / 10 9 8 .',T+' / . 10 9 8'],[T+' / 10 9 8 7'],128),
 6:([T+' / 10 9 8 7'],[T+' / 10 9 8 7 / . . . 6'],96),
 5:([T+' / 10 9 8 7 / . . . 6',T+' / 10 9 8 7 / . . 6 .',T+' / 10 9 8 7 / . 6 . .',T+' / 10 9 8 7 / 6 . . .'],[T+' / 10 9 8 7 / . . 5 6'],64),
 4:([T+' / 10 9 8 7 / . . 5 6',T+' / 10 9 8 7 / . 5 6 .',T+' / 10 9 8 7 / 5 6 . .'],[T+' / 10 9 8 7 / . 4 5 6',T+' / 10 9 8 7 / . . 5 6 / . . . 4'],48),
}
out=open(f'{D}/units.out','a')
for G in [int(x) for x in sys.argv[1:]]:
    layouts,homes,ot=UNITS[G]; arrs=[lay(s) for s in layouts]; ws=sum(1<<v for v in arrs[0] if v); pool=[]
    for a in arrs:
        for i in range(15,-1,-1):
            if a[i]==0: b=list(a); b[i]=1; pool.append(pack(b)); break
    pf=f'{D}/unit{G}_pool.bin'; np.array(pool,dtype=np.uint64).tofile(pf)
    cmd=['nice','taskset','-c','0',BLKU,str(G),pf,'--smin',str(ws),'--target',str(G),'--scap',str(ws+(1<<G)+ot),'--min','1','--hcap',str(((1<<G)+ot)//2),'--homew',','.join(hexpat(h) for h in homes),'--away','0','--u16','--probe',pf,f'{D}/unit{G}_vals.txt','--maskout',f'{M}/u{G}']
    r=subprocess.run(cmd,capture_output=True,text=True)
    info=[l for l in r.stdout.split('\n') if l.startswith('G =') or 'mask table' in l or 'probe: mean' in l]
    du=subprocess.run(['du','-sh',f'{M}/u{G}'],capture_output=True,text=True).stdout.split()[0] if os.path.isdir(f'{M}/u{G}') else '?'
    out.write(f"unit {1<<G:4d}: {len(arrs)} layouts of the large tiles, {info[0].split('tile sums')[1].split(',')[1].strip() if info else r.stderr[-200:]}, table {du}, value from an almost empty area {info[-1].split('mean value')[1].split()[0] if info and 'mean value' in info[-1] else '?'}\n"); out.flush()
