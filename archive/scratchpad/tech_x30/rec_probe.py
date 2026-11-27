# Ask the record program's standalone AI (search + the 3 MB built-in L3 tables, no downloaded tables) for its move on
# our boards. Run with cwd = the record copy. Input: pool of u64 (our encoding, cell i at nibble i, board to move) and a
# second file with our played afterstates. Output per board: idx, our move, their move, source, depth, 4 scores, time.
import sys, time, numpy as np
sys.path.insert(0, '.')
from engine_core.AIPlayer import CoreAILogic, Dispatcher
from backend.ai_decision import choose_full_ai_move
from engine_core.BoardMover import decode_board, s_move_board
from native_core import ai_core
pool=np.fromfile(sys.argv[1],'<u8'); aft=np.fromfile(sys.argv[2],'<u8'); out=open(sys.argv[3],'w')
lo=int(sys.argv[4]); hi=min(int(sys.argv[5]),len(pool)); ratio=float(sys.argv[6]); thr=int(sys.argv[7])
def conv(b):  # ours -> theirs: reverse nibble order
    b=int(b); r=0
    for i in range(16): r|=((b>>(4*i))&15)<<(4*(15-i))
    return r
M={1:'L',2:'R',3:'U',4:'D'}
# check the conversion and the direction codes on the first boards: their afterstate of our move must equal ours
player=None; logic=CoreAILogic()
_pis=CoreAILogic.perform_iterative_search
LAST=[None]
def _wrap(self,*a,**k):
    r=_pis(self,*a,**k); LAST[0]=list(r[2]); return r
CoreAILogic.perform_iterative_search=_wrap
for k in range(lo,hi):
    ob=conv(pool[k]); oa=conv(aft[k])
    our='?'
    for c in (1,2,3,4):
        mb,_=s_move_board(np.uint64(ob),c)
        if int(mb)==oa: our=M[c]
    board=decode_board(np.uint64(ob))
    disp=Dispatcher(board,np.uint64(ob))
    if player is None:
        player=ai_core.AIPlayer(ob); player.max_threads=thr
    t0=time.perf_counter()
    def fp(be,sr,tr):
        player.reset_board(int(be)); player.update_spawn_rate(float(sr)); logic.time_limit_ratio=float(tr); return player,logic
    dec=choose_full_ai_move(board_encoded=ob,board=board,dispatcher=disp,fallback_provider=fp,spawn_rate4=0.1,time_limit_ratio=ratio,allow_resolve_32768=True)
    dt=time.perf_counter()-t0
    d=dec.direction[0].upper() if dec.direction else '-'
    sc=LAST[0] if (LAST[0] and len(LAST[0])==4) else list(player.scores); LAST[0]=None
    out.write(f"{k} {our} {d} {dec.source} {logic.last_depth if dec.source!='AI' or True else 0} {int(player.masked_count)} {int(player.prune)} {int(player.do_check)} {' '.join(str(int(s)) for s in sc)} {dt:.4f}\n"); out.flush()
