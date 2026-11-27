import pickle, collections, numpy as np, sys
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pred/pred2.py').read().split('rows = []')[0])
def frame(t, T=6):
    o = orient(t)
    if o is None: return None
    L = 1
    while L < 16 and o[SNAKE[L]] >= T and o[SNAKE[L]] < o[SNAKE[L - 1]]: L += 1
    end = SNAKE[L - 1]; slot = SNAKE[L] if L < 16 else None
    need = o[end] - 1; chain = set(SNAKE[:L]); work = [i for i in range(16) if i not in chain]
    f = {'L': L}
    f['slot_need'] = int(slot is not None and o[slot] == need)
    pos = [i for i in work if o[i] == need]
    f['need_where'] = 'at slot' if f['slot_need'] else ('next to slot' if any(i in nb(slot) for i in pos) else ('elsewhere' if pos else 'absent'))
    f['work_pairs'] = sum(1 for i in work for j in nb(i) if j > i and j in work and o[i] == o[j] and o[i] > 0)
    f['big_off_chain'] = sum(1 for i in work if o[i] >= T)
    return f
