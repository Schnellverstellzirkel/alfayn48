#!/bin/bash
# techniques agent A, 2026-11-21: fresh retest of the umm class "tile sum 30720 to 31743" (split2: +11.5 +- 4.1, n 61), with the networks
# agent's harness (ub.sh, copied): dump base play on seed 17 from r4w_28672_b, keep one board per game in the window with a gap in the
# mid or big band (3,162 to 100,000), then two paired arms from those boards with G2048_UMMFIRST=1: A plain, B --umm 0. CPU path.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_umm; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_FLIGHT=0 G2048_HUGE=0 PLAYER_CONF=$D/ls0_frozen.conf PLAYER_BIN=$M/bin/luck_v22u
N=$(( $(stat -c %s $M/pools/r4w_28672_b.bin) / 8 ))
G2048_UMDUMP=1 bash runs/player.sh $N 17 $D/dump.out $M/pools/r4w_28672_b.bin > $D/dump.txt 2>&1
python3 - <<'PY'
import struct, glob
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_umm'
seen=set(); keep=[]
for f in [D+'/dump.log', D+'/dump.txt']:
    try: L=open(f).read().split('\n')
    except OSError: continue
    for l in L:
        p=l.split()
        if len(p)>=9 and p[0]=='umdump':
            g=int(p[1]); s=int(p[4]); gap=float(p[8])-float(p[7])
            if g not in seen and 30720<=s<31744 and 3162<=gap<100000: seen.add(g); keep.append((g,int(p[3],16),s,gap))
keep.sort(); open(D+'/pool.bin','wb').write(b''.join(struct.pack('<Q',b) for _,b,_,_ in keep)); open(D+'/pool.txt','w').write(''.join(f"{g} {b:016x} {s} {gap:.0f}\n" for g,b,s,gap in keep))
print(len(keep),'boards')
PY
K=$(( $(stat -c %s $D/pool.bin) / 8 ))
G2048_UMMFIRST=1 bash runs/player.sh $K 13 $D/A.out $D/pool.bin > $D/A.txt 2>&1
G2048_UMMFIRST=1 bash runs/player.sh $K 13 $D/B.out $D/pool.bin --umm 0 > $D/B.txt 2>&1
echo "umm 30720-31743 retest: $K boards | $(grep -h overruled $D/B.log | sed 's/.*game//') | $(python3 runs/luckfit.py $D/A.out --pair $D/B.out | tail -1)" > $D/result.txt
