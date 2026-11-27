import re, sys, collections
g = collections.Counter(); osym = collections.Counter(); n = 0
for l in open(sys.argv[1]):
    m = re.match(r'\s*(\d+)\s+(\S+)\s+(.*)\s+\((.*)\)\s*$', l)
    if not m: continue
    tid, ip, sym, dso = m.groups(); n += 1
    if tid == sys.argv[2]: c = 'server thread'
    elif 'kernel' in dso or sym.startswith('[unknown]') and ip.startswith('ffff'): c = 'kernel'
    elif 'GS>::ensure' in sym: c = 'ensure'
    elif any(x in sym for x in ['GS>::fbest', 'GS>::fchance', 'LASTMEAN', 'fbest_fz', 'lam_mix', 'lamgate']): c = 'fbest/fchance'
    elif any(x in sym.lower() for x in ['umask', 'blku', 'blkt', 'blkl', 'uni>', 'sqpol', 'relax']): c = 'tables and masks'
    elif any(x in sym for x in ['repr_frames', 'tb::', 'envtab', 'zread', 'Frame', 'pread']) or 'zstd' in dso: c = 'frames and envelope'
    elif any(x in sym for x in ['memmove', 'malloc', 'free', 'memset', 'realloc', 'raw_vec', 'FlatMap', 'spec_from_iter', 'StepBy', 'memcpy', 'cfree']): c = 'copies and allocation'
    elif 'swapcontext' in sym or 'par_games' in sym or 'co_' in sym: c = 'coroutine switches'
    elif 'cuda' in dso: c = 'libcuda'
    elif 'crossbeam' in sym or 'rayon' in sym: c = 'rayon'
    else: c = 'other'; osym[sym[:90]] += 1
    g[c] += 1
for k, v in g.most_common(): print(f'{100 * v / n:6.2f}  {k}')
print('other, largest:'); [print(f'   {100 * v / n:5.2f} {k}') for k, v in osym.most_common(15)]
