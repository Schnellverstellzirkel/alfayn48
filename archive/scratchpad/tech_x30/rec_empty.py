# Play the record program's standalone AI (search + built-in L3, no downloaded tables) from our boards (our encoding,
# afterstates: a tile spawns first) until a 32768 forms or the game ends. cwd = the record copy.
# args: pool lo hi out time_ratio threads seed
# rec_empty.py: the same from an empty board (pool ignored: game k starts with two spawned tiles), progress to stderr every 1000 moves
import sys, time, random, numpy as np
sys.path.insert(0,'.')
from backend.ai_batch import BatchAIRuntime, _spawn_tile, DIRECTION_CODES
from engine_core.BoardMover import decode_board, s_move_board
lo,hi=int(sys.argv[2]),int(sys.argv[3]); out=open(sys.argv[4],'a')
ratio=float(sys.argv[5]); thr=int(sys.argv[6]); seed=int(sys.argv[7]); trace=open(sys.argv[4]+'.trace','ab')
def conv(b):
    b=int(b); r=0
    for i in range(16): r|=((b>>(4*i))&15)<<(4*(15-i))
    return r
for k in range(lo,hi):
    rng=random.Random(seed*100003+k); be=_spawn_tile(_spawn_tile(0,0.1,rng),0.1,rng); board=decode_board(np.uint64(be))
    rt=BatchAIRuntime(be,board,threads_per_game=thr,spawn_rate4=0.1,time_ratio=ratio)
    t0=time.perf_counter(); steps=0; won=0; src={}; tr=[conv(be)]
    while True:
        if int(board.max())>=32768: won=1; break
        dec=rt.choose(be,board,allow_resolve_32768=True)
        if dec.direction not in DIRECTION_CODES: break
        mb,_=s_move_board(np.uint64(be),DIRECTION_CODES[dec.direction]); mb=int(mb)
        if mb==be: break
        s='L3' if dec.source.startswith('L3') else 'AI'; src[s]=src.get(s,0)+1
        tr.append(conv(mb)); be=_spawn_tile(mb,0.1,rng); board=decode_board(np.uint64(be)); steps+=1; tr.append(conv(be))
        if steps%1000==0: print(k,steps,int(board.sum()),f'{time.perf_counter()-t0:.0f}',file=sys.stderr,flush=True)
    tr.append(0); np.array(tr,dtype='<u8').tofile(trace); trace.flush()
    out.write(f"{k} {won} {int(board.sum())} {steps} {src.get('L3',0)} {time.perf_counter()-t0:.1f}\n"); out.flush()
