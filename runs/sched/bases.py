#!/usr/bin/env python3
"""runs/sched/bases.py (scheduling agent, 2026-11-23 23:30, throughput idea 2): the catalog of base runs with their traces.

A base run is the player of a conf (PLAYER_CONF, default runs/player.conf) played over a pool (or from an empty board) with
one seed, with --trace --tracex. Any later arm that plays as the base under a tile sum LO can be read against it with
--follow TRACE:OUT:LO (18 to 36 times cheaper per paired read, measured 2026-11-23). Game g depends only on the seed and g
(luck --first keeps the absolute game number), so a base of G games serves every request of G games or fewer, and every
--first chunk inside it.

The key is what decides the play: the conf file, the luck binary, the network, the env (G2048_*, PLAYER_* except
PLAYER_CONF, PLAYER_DROP and PLAYER_BIN) and the size and time of every file the conf names (tables, frames, envelope).
An arm sets PLAYER_DROP itself, so the base key leaves it out on purpose.

  bases.py key                          print the key of the present conf and env
  bases.py find POOL SEED GAMES         print "OUT TRACE" of a base that serves the request (exit 1 if none)
  bases.py make POOL SEED GAMES [--chunk N]   find, or play the base now (under a lock) and register it; print "OUT TRACE";
                                        with --chunk, in chunks of N games (luck --first) that a stopped job keeps
  bases.py list                         every base in the catalog, the ones of the present key first
  bases.py adopt OUT TRACE POOL SEED [--started EPOCH]   register a base made earlier, if no file of the key changed after it
                                        started; TRACE "-" registers an out-only base (a paired read needs no trace, --follow does),
                                        timed from --started or the out file's birth
  bases.py find POOL SEED GAMES --out-only   as find, out-only bases too (prints "OUT -"); for runs/pairtest.sh
POOL "-" is an empty board. The catalog is /mnt/steamlibrary/g2048math/traces/catalog.jsonl; the files are in traces/base/.
Run make through runs/qrun.sh (it plays the full player).
"""
import fcntl, hashlib, json, os, subprocess, sys, time
ROOT = '/home/amipo/workspace/Glass-of-water/g2048'
T = '/mnt/steamlibrary/g2048math/traces'; CAT = T + '/catalog.jsonl'; DIR = T + '/base'
BIN_DEFAULT = '/mnt/steamlibrary/g2048math/bin/luck_trim2'   # 08:22 (was luck_fol2, same bytes; 0.77 GB less per client following at 16384)
# binaries checked to write the same bytes as another: the key uses the first one's md5 (2026-11-24 00:11: luck_fol2, the
# shared tree with the pool fix, equals luck_fol on split28672 seed 1 base and sq8y --follow 31744, 16 games each, and
# 10 games from empty seed 9901)
# 2026-11-24 04:15 (architecture agent): bin/luck_arms (shared tree with --arms) equals luck_fol on split28672 seed 1, 24 games plain
# and 7 follow arms (N/armchk.log, SPEED.md)
# 2026-11-24 05:35 (architecture agent): bin/luck_armo (--arms, --armopt, --aftershock) equals the base on own16384 seed 2 and
# split28672 seed 1 flags off (N/aschk2.log, N/armchk2.log)
SAME_BYTES = {'accdca78269fdaddd71d3250def95ead': '5f0c6a2e', 'ea8a776f1ab2824dce3fee007e1dc677': '5f0c6a2e', 'cdcab784f4545bf79cd9a667be77b44d': '5f0c6a2e',
              '8073204318f67946e1b82be2c97ecd97': '5f0c6a2e', 'e7a9dae4721be7d90d405285cb64284a': '5f0c6a2e',
              '0ad7eb0f11107b69720ae81c32982e37': '5f0c6a2e', '54fa50d265dafc635ee6abd0445658b0': '5f0c6a2e',
              'f01a0ef07b56c92a56badb78e85adabc': '5f0c6a2e'}   # 2026-11-24 21:00 luck_v26: G2048_CHAINSTORE advisor off unless set, a dead card thread prints its CUDA error and exits 3 (was a RecvError panic), card allocations wait up to G2048_ALLOCWAIT s (architecture: same out on 64 games from empty seed 81 with the live conf, f512 and f512l0; same trace with f512 --trace --tracex)   # 17:07 luck_v25: depth-2 card path behind G2048_LEV, 0 by default (architecture: same bytes, SPEED.md adchk25, d2sp8, sat2)   # 14:20 luck_v24: G2048_TAPE/TPF one-walk search, off by default (architecture: same bytes on 1,000 games seed 51 against pp_live1, 500 games seed 52 TAPE on and off against luck_v23, tp2)   # 09:32 luck_trim2: --follow keeps only the games of the --first window (architecture, same bytes in three 16-game checks); 08:22 luck_trim: the follow trace cut at the largest LO (architecture's trimchk, same bytes as luck_fol2 at 16384, 31744 and --arms)
# confs checked to write the same bytes as another: the key uses the older one's md5 (2026-11-24 03:20, architecture agent:
# runs/player.conf FLIGHT 256 -> 1024 and its comment, same bytes on 1,500 games of split28672 seed 51, ct5chk and ct6a in SPEED.md)
SAME_CONF = {'7e65e204e38e910e868ab59116edd6bf': 'c0761c277be8d18daf8a2d745154ad8d'}
# 2026-11-24 03:25 (scheduling agent, on the architecture agent's idea): a conf is also known by its moves-only form, its lines
# without blanks, comment lines and the FLIGHT= line (FLIGHT never changes a move: same bytes at 256, 1024, 2048 and 4096 in
# ct6a). A conf whose full md5 is in no table is keyed by SAME_CANON of that form, else by the form itself, so a comment or
# FLIGHT edit keeps the key. The form of the live conf maps to the md5 the six live bases were keyed with.
# 2026-11-24 06:20 (architecture agent): G2048_PIPE=6 in place of G2048_PIPEAUTO=28672:0.5 in the conf, same bytes (pipechk, SPEED.md)
SAME_CANON = {'7bb1eeb4aecaae3a0553ec9a866e18ca': 'c0761c277be8d18daf8a2d745154ad8d', 'e10c5bf641eca485985ecda4c77c5096': 'c0761c277be8d18daf8a2d745154ad8d', '1cdfa42b1a7c969cbcb1b1f319b99d8e': 'c0761c277be8d18daf8a2d745154ad8d', '72c3acf8a9b117a4f0717eb2880828ad': 'c0761c277be8d18daf8a2d745154ad8d', 'fb29c2a47171f7acc0373aa25fa8b35b': 'c0761c277be8d18daf8a2d745154ad8d', '7360fef9e97f0f172273286579c56988': 'c0761c277be8d18daf8a2d745154ad8d', '938f02c529144602f9742fe9a187f416': 'c0761c277be8d18daf8a2d745154ad8d'}   # 21:03: the live conf with BIN=$M/bin/luck_v26 (architecture; v26 maps to the v25 bytes in SAME_BYTES, the 16-game trace check decides the swap)   # 18:45: the v25 conf with 'export G2048_LEV=0' (the v24 path of luck_v25, the default when LEV is unset; architecture: same bytes at seed 52 with LEV unset against luck_v23)   # 09:58: the live conf with 'export G2048_TSHRINK=1' as its last line (architecture's TSHRINK, same bytes)
def canon_md5(p):
    import re
    L = [l.strip() for l in open(p)]
    return hashlib.md5('\n'.join(l for l in L if l and not l.startswith('#') and not re.match(r'FLIGHT=', l)).encode()).hexdigest()

# env that does not change a move: the arm's own drop list, the binary (hashed apart), the planner's job name and the
# shared-weight plumbing of the card (the bytes are the same with or without the shared copy, checked 2026-11-23 08:20)
NEUTRAL = {'PLAYER_CONF', 'PLAYER_DROP', 'PLAYER_BIN', 'G2048_QJOB', 'G2048_GPUW', 'G2048_GPUCHUNK', 'G2048_GPUWAIT', 'G2048_PIPE', 'G2048_PIPEAUTO', 'G2048_TSHRINK', 'G2048_TAPE', 'G2048_TPF', 'G2048_LEV', 'G2048_ALLOCWAIT'}   # ALLOCWAIT (21:00): how long a card allocation waits for room, no value changes (architecture); CHAINSTORE, CSCHECK and CSDUMP change play and stay in the key   # LEV (17:07): depth-2 nodes valued on the card, same bytes (architecture)   # TAPE, TPF (14:20): one walk with prefetch, same bytes (architecture)   # TSHRINK (09:58): tables rebuilt at a new root, values do not depend on table size (architecture: same bytes on 1,000 games)   # PIPE: which games share a request, no value changes (fastgpu.rs)
BIN_OLD = '/mnt/steamlibrary/g2048math/bin/luck_fol'
def md5f(p, n=None):
    h = hashlib.md5()
    with open(p, 'rb') as f:
        for c in iter(lambda: f.read(1 << 20), b''): h.update(c)
    return h.hexdigest()[:n] if n else h.hexdigest()

def key():
    conf = os.environ.get('PLAYER_CONF', 'runs/player.conf'); b = os.environ.get('PLAYER_BIN', BIN_DEFAULT)
    # every path the conf names, with its size and time (a rebuilt table or a new frame changes the key)
    sh = (f'cd {ROOT}; . "{conf}"; for p in "$NET" "${{PLAYER_NET:-}}" "$ENVPOL" "${{UMASK[@]}}" "${{UMASKREL[@]}}" "${{UMASKREL2[@]}}"; do '
          '[ -n "$p" ] || continue; [ -d "$p" ] && p="$p/meta.txt"; stat -c "%n %s %Y" "$p" 2>/dev/null; done; '
          'stat -c "%n %s %Y" $M/tb/*.pol.done $M/tb/*.pol 2>/dev/null')
    files = subprocess.run(['bash', '-c', sh], capture_output=True, text=True).stdout
    env = sorted(f'{k}={v}' for k, v in os.environ.items() if k.startswith(('G2048_', 'PLAYER_')) and k not in NEUTRAL)
    bm = md5f(b); bk = next((v for k, v in SAME_BYTES.items() if k == bm), None)
    bk = bm if bk is None else next(m for m in (md5f(BIN_OLD),) if m.startswith(bk))   # the md5 the old bases were keyed with
    cm = md5f(os.path.join(ROOT, conf))
    if cm in SAME_CONF: cm = SAME_CONF[cm]
    else: cn = canon_md5(os.path.join(ROOT, conf)); cm = SAME_CANON.get(cn, cn)
    h = hashlib.md5('\n'.join([cm, bk, files, *env]).encode()).hexdigest()[:12]
    return h, dict(conf=conf, conf_md5=md5f(os.path.join(ROOT, conf), 10), bin=b, bin_md5=bm[:10], env=env)

def pool_id(p): return ('empty', '-') if p == '-' else (os.path.basename(p).rsplit('.', 1)[0], md5f(p, 10))

def entries():
    try: return [json.loads(l) for l in open(CAT) if l.strip()]
    except FileNotFoundError: return []

def find(pool, seed, games, k=None, out_only=False):
    k = k or key()[0]; pn, pm = pool_id(pool)
    ok = [e for e in entries() if e['key'] == k and e['pool_md5'] == pm and e['seed'] == seed and e['games'] >= games
          and os.path.exists(e['out']) and os.path.getsize(e['out']) > 0 and (os.path.exists(e['tr']) or (out_only and not e['tr']))]
    return min(ok, key=lambda e: e['games']) if ok else None

def make(pool, seed, games, chunk=0):
    k, info = key(); e = find(pool, seed, games, k)
    if e: return e
    pn, pm = pool_id(pool); os.makedirs(DIR, exist_ok=True); B = f'{DIR}/c_{k}_{pn}_{games}_{seed}'
    with open(B + '.lock', 'w') as lk:
        fcntl.flock(lk, fcntl.LOCK_EX)
        e = find(pool, seed, games, k)
        if e: return e
        t0 = time.time(); env = dict(os.environ); env.setdefault('PLAYER_BIN', BIN_DEFAULT); env.pop('PLAYER_DROP', None)
        PA = [''] if pool == '-' else [pool]
        if chunk:   # 2026-11-24 01:05: in chunks of CHUNK games with luck --first (the chunks concatenated are one run), so a
            # stopped job (a card filler that yields) loses one chunk only; finished chunks stay in B.parts/ and are reused
            os.makedirs(B + '.parts', exist_ok=True); nk = (games + chunk - 1) // chunk
            for c in range(nk):
                n = min(chunk, games - c * chunk); po, pt = f'{B}.parts/{c}.out', f'{B}.parts/{c}.tr'
                if os.path.exists(po) and sum(1 for _ in open(po)) == n and os.path.exists(pt): continue
                r = subprocess.run(['bash', 'runs/player.sh', str(n), str(seed), f'{B}.parts/{c}.part.out'] + PA + ['--first', str(c * chunk), '--trace', pt, '--tracex'],
                                   cwd=ROOT, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                m = sum(1 for _ in open(f'{B}.parts/{c}.part.out')) if os.path.exists(f'{B}.parts/{c}.part.out') else 0
                if r.returncode != 0 or m != n: sys.exit(f'bases: chunk {c} failed (exit {r.returncode}, {m} of {n} games, {B}.parts/{c}.part.log)')
                os.replace(f'{B}.parts/{c}.part.out', po); print(f'bases: chunk {c + 1} of {nk} ({n} games) at {time.strftime("%H:%M:%S")}', flush=True)
            with open(B + '.part.out', 'wb') as fo, open(B + '.tr', 'wb') as ft:
                for c in range(nk): fo.write(open(f'{B}.parts/{c}.out', 'rb').read()); ft.write(open(f'{B}.parts/{c}.tr', 'rb').read())
            open(B + '.part.log', 'w').write(f'chunked base: {nk} chunks of {chunk} games, logs in {B}.parts/\n')
        else:
            cmd = ['bash', 'runs/player.sh', str(games), str(seed), B + '.part.out'] + PA + ['--trace', B + '.tr', '--tracex']
            r = subprocess.run(cmd, cwd=ROOT, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            n = sum(1 for _ in open(B + '.part.out')) if os.path.exists(B + '.part.out') else 0
            if r.returncode != 0 or n != games: sys.exit(f'bases: the base failed (exit {r.returncode}, {n} of {games} games, {B}.part.log)')
        os.replace(B + '.part.out', B + '.out'); os.replace(B + '.part.log', B + '.log')
        e = dict(key=k, pool=pool, pool_name=pn, pool_md5=pm, seed=seed, games=games, out=B + '.out', tr=B + '.tr',
                 made=time.strftime('%Y-%m-%d %H:%M'), wall_s=round(time.time() - t0), **info)
        with open(CAT, 'a') as f: fcntl.flock(f, fcntl.LOCK_EX); f.write(json.dumps(e) + '\n')
        return e

if __name__ == '__main__':
    a = sys.argv[1:]; os.chdir(ROOT)
    if not a: sys.exit(__doc__)
    if a[0] == 'key': k, info = key(); print(k, json.dumps(info))
    elif a[0] == 'busy':   # busy POOL SEED GAMES (10:25): exit 0 when another process is making that base now (its lock is held)
        k, info = key(); pn, pm = pool_id(a[1]); B = f'{DIR}/c_{k}_{pn}_{int(a[3])}_{int(a[2])}'
        if not os.path.exists(B + '.lock'): sys.exit(1)
        with open(B + '.lock', 'a') as lk:
            try: fcntl.flock(lk, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except OSError: sys.exit(0)
        sys.exit(1)
    elif a[0] in ('find', 'make'):
        e = find(a[1], int(a[2]), int(a[3]), out_only='--out-only' in a) if a[0] == 'find' else make(a[1], int(a[2]), int(a[3]), int(a[5]) if len(a) > 5 and a[4] == '--chunk' else 0)
        if not e: sys.exit(1)
        print(e['out'], e['tr'] or '-')
    elif a[0] == 'adopt':   # adopt OUT TRACE POOL SEED: register a finished base made with the present key (checked by file times)
        o, tr, pool, seed = a[1], a[2], a[3], int(a[4]); k, info = key()
        # 2026-11-25 22:40: TRACE "-" is an out-only base (runs/pairtest.sh reads the control arm from it), timed by --started EPOCH
        # (the first chunk's start when the out was put together later) or by the out's birth
        ts = tr if tr != '-' else o
        t0 = float(a[a.index('--started') + 1]) if '--started' in a else float(subprocess.run(['stat', '-c', '%W', ts], capture_output=True, text=True).stdout or 0)
        sh = (f'cd {ROOT}; . "{info["conf"]}"; for p in "{info["conf"]}" "$NET" "$ENVPOL" "${{UMASK[@]}}" "${{UMASKREL[@]}}" "${{UMASKREL2[@]}}" {info["bin"]}; do '
              '[ -n "$p" ] || continue; [ -d "$p" ] && p="$p/meta.txt"; stat -c "%Y %n" "$p"; done; stat -c "%Y %n" $M/tb/*.pol.done $M/tb/*.pol 2>/dev/null')
        newest = max((l.split(' ', 1) for l in subprocess.run(['bash', '-c', sh], capture_output=True, text=True).stdout.split('\n') if l), key=lambda v: int(v[0]))
        if not t0 or int(newest[0]) >= t0: sys.exit(f'bases: not adopted: {newest[1]} changed after the base started (or no birth time)')
        pn, pm = pool_id(pool); g = sum(1 for _ in open(o))
        e = dict(key=k, pool=pool, pool_name=pn, pool_md5=pm, seed=seed, games=g, out=os.path.abspath(o), tr=os.path.abspath(tr) if tr != '-' else '',
                 made=time.strftime('%Y-%m-%d %H:%M', time.localtime(t0)), wall_s=0, adopted=True, **info)
        with open(CAT, 'a') as f: fcntl.flock(f, fcntl.LOCK_EX); f.write(json.dumps(e) + '\n')
        print('adopted', o, g, 'games, key', k)
    elif a[0] == 'list':
        k = key()[0]
        for e in sorted(entries(), key=lambda e: (e['key'] != k, e['made'])):
            print(f"{'*' if e['key'] == k else ' '} {e['key']} {e['pool_name']:>14} seed {e['seed']:>6} {e['games']:>6} games  {e['made']}  {e['wall_s']} s  {e['out']}")
    else: sys.exit(__doc__)
