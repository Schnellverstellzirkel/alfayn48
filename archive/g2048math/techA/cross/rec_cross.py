# rec_cross.py LINES META OUT RATIO THREADS SEED: the record's standalone AI (search + built-in L3, no tables) from 30720 starts.
# LINES holds, per game, the source line A0 B1 A1 B2 ... 0 (our cell order). The replay plays from B1 (the source spawn) and keeps
# the source spawns while the record's afterstate equals the source afterstate; at the first move where it differs (the record
# leaves the source line) it records that board and both moves, and spawns from its own RNG from then on.
# OUT lines: j side src srcwon won finalsum steps L3moves secs div_step div_sum div_board src_after rec_after (our cell order).
# Trace OUT.trace: b a b a ... 0 per game, our cell order. cwd = the record copy.
import sys, time, random, numpy as np
sys.path.insert(0,'.')
from backend.ai_batch import BatchAIRuntime, _spawn_tile, DIRECTION_CODES
from engine_core.BoardMover import decode_board, s_move_board
d=np.fromfile(sys.argv[1],'<u8'); M=[l.split() for l in open(sys.argv[2])]; out=open(sys.argv[3],'a')
ratio=float(sys.argv[4]); thr=int(sys.argv[5]); seed=int(sys.argv[6]); trace=open(sys.argv[3]+'.trace','ab')
z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
maxsteps=int(__import__('os').environ.get('MAXSTEPS','0'))
done=set(int(l.split()[0]) for l in open(sys.argv[3])) if __import__('os').path.getsize(sys.argv[3]) else set()
def conv(b):   # our cell order <-> the record's nibble order (an involution)
    b=int(b); r=0
    for i in range(16): r|=((b>>(4*i))&15)<<(4*(15-i))
    return r
tsum=lambda b: sum(1<<((b>>(4*i))&15) for i in range(16) if (b>>(4*i))&15)
for j,(a0,e0) in enumerate(zip(st,z)):
    if j in done: continue
    line=[int(x) for x in d[a0:e0]]; side,src,srcwon,_=M[j]
    rng=random.Random(seed*100003+j)
    follow=len(line)>1; i=1
    be=conv(line[1]) if follow else _spawn_tile(conv(line[0]),0.1,rng)
    board=decode_board(np.uint64(be))
    rt=BatchAIRuntime(be,board,threads_per_game=thr,spawn_rate4=0.1,time_ratio=ratio)
    t0=time.perf_counter(); steps=0; won=0; L3=0; tr=[conv(be)]; div=(-1,0,0,0,0)
    while True:
        if int(board.max())>=32768: won=1; break
        if maxsteps and steps>=maxsteps: break
        dec=rt.choose(be,board,allow_resolve_32768=True)
        if dec.direction not in DIRECTION_CODES: break
        mb,_=s_move_board(np.uint64(be),DIRECTION_CODES[dec.direction]); mb=int(mb)
        if mb==be: break
        if dec.source.startswith('L3'): L3+=1
        tr.append(conv(mb)); steps+=1
        if follow:
            srcA=line[i+1] if i+1<len(line) else None
            if srcA is not None and conv(mb)==srcA and i+2<len(line):
                i+=2; be=conv(line[i])
            else:
                if srcA is not None and conv(mb)!=srcA: div=(steps-1,tsum(conv(be)),conv(be),srcA,conv(mb))
                follow=False; be=_spawn_tile(mb,0.1,rng)
        else:
            be=_spawn_tile(mb,0.1,rng)
        board=decode_board(np.uint64(be)); tr.append(conv(be))
    tr.append(0); np.array(tr,dtype='<u8').tofile(trace); trace.flush()
    out.write(f"{j} {side} {src} {srcwon} {won} {int(board.sum())} {steps} {L3} {time.perf_counter()-t0:.1f} {div[0]} {div[1]} {div[2]:016x} {div[3]:016x} {div[4]:016x}\n"); out.flush()
