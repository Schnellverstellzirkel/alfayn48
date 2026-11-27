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
  bases.py make POOL SEED GAMES         find, or play the base now (under a lock) and register it; print "OUT TRACE"
  bases.py list                         every base in the catalog, the ones of the present key first
  bases.py adopt OUT TRACE POOL SEED    register a base made earlier, if no file of the key changed after it started
POOL "-" is an empty board. The catalog is /mnt/steamlibrary/g2048math/traces/catalog.jsonl; the files are in traces/base/.
Run make through runs/qrun.sh (it plays the full player).
"""
import fcntl, hashlib, json, os, subprocess, sys, time
ROOT = '/home/amipo/workspace/Glass-of-water/g2048'
T = '/mnt/steamlibrary/g2048math/traces'; CAT = T + '/catalog.jsonl'; DIR = T + '/base'
BIN_DEFAULT = '/mnt/steamlibrary/g2048math/bin/luck_fol'

# env that does not change a move: the arm's own drop list, the binary (hashed apart), the planner's job name and the
# shared-weight plumbing of the card (the bytes are the same with or without the shared copy, checked 2026-11-23 08:20)
NEUTRAL = {'PLAYER_CONF', 'PLAYER_DROP', 'PLAYER_BIN', 'G2048_QJOB', 'G2048_GPUW', 'G2048_GPUCHUNK', 'G2048_GPUWAIT'}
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
    h = hashlib.md5('\n'.join([md5f(os.path.join(ROOT, conf)), md5f(b), files, *env]).encode()).hexdigest()[:12]
    return h, dict(conf=conf, conf_md5=md5f(os.path.join(ROOT, conf), 10), bin=b, bin_md5=md5f(b, 10), env=env)

def pool_id(p): return ('empty', '-') if p == '-' else (os.path.basename(p).rsplit('.', 1)[0], md5f(p, 10))

def entries():
    try: return [json.loads(l) for l in open(CAT) if l.strip()]
    except FileNotFoundError: return []

def find(pool, seed, games, k=None):
    k = k or key()[0]; pn, pm = pool_id(pool)
    ok = [e for e in entries() if e['key'] == k and e['pool_md5'] == pm and e['seed'] == seed and e['games'] >= games
          and os.path.getsize(e['out']) > 0 and os.path.exists(e['tr'])]
    return min(ok, key=lambda e: e['games']) if ok else None

def make(pool, seed, games):
    k, info = key(); e = find(pool, seed, games, k)
    if e: return e
    pn, pm = pool_id(pool); os.makedirs(DIR, exist_ok=True); B = f'{DIR}/c_{k}_{pn}_{games}_{seed}'
    with open(B + '.lock', 'w') as lk:
        fcntl.flock(lk, fcntl.LOCK_EX)
        e = find(pool, seed, games, k)
        if e: return e
        t0 = time.time(); env = dict(os.environ); env.setdefault('PLAYER_BIN', BIN_DEFAULT); env.pop('PLAYER_DROP', None)
        cmd = ['bash', 'runs/player.sh', str(games), str(seed), B + '.part.out'] + ([] if pool == '-' else [pool]) + ['--trace', B + '.tr', '--tracex']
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
    elif a[0] in ('find', 'make'):
        e = (find if a[0] == 'find' else make)(a[1], int(a[2]), int(a[3]))
        if not e: sys.exit(1)
        print(e['out'], e['tr'])
    elif a[0] == 'adopt':   # adopt OUT TRACE POOL SEED: register a finished base made with the present key (checked by file times)
        o, tr, pool, seed = a[1], a[2], a[3], int(a[4]); k, info = key(); t0 = os.stat(tr).st_birthtime if hasattr(os.stat(tr), 'st_birthtime') else None
        t0 = t0 or float(subprocess.run(['stat', '-c', '%W', tr], capture_output=True, text=True).stdout or 0)
        sh = (f'cd {ROOT}; . "{info["conf"]}"; for p in "{info["conf"]}" "$NET" "$ENVPOL" "${{UMASK[@]}}" "${{UMASKREL[@]}}" "${{UMASKREL2[@]}}" {info["bin"]}; do '
              '[ -n "$p" ] || continue; [ -d "$p" ] && p="$p/meta.txt"; stat -c "%Y %n" "$p"; done; stat -c "%Y %n" $M/tb/*.pol.done $M/tb/*.pol 2>/dev/null')
        newest = max((l.split(' ', 1) for l in subprocess.run(['bash', '-c', sh], capture_output=True, text=True).stdout.split('\n') if l), key=lambda v: int(v[0]))
        if not t0 or int(newest[0]) >= t0: sys.exit(f'bases: not adopted: {newest[1]} changed after the base started (or no birth time)')
        pn, pm = pool_id(pool); g = sum(1 for _ in open(o))
        e = dict(key=k, pool=pool, pool_name=pn, pool_md5=pm, seed=seed, games=g, out=os.path.abspath(o), tr=os.path.abspath(tr),
                 made=time.strftime('%Y-%m-%d %H:%M', time.localtime(t0)), wall_s=0, adopted=True, **info)
        with open(CAT, 'a') as f: fcntl.flock(f, fcntl.LOCK_EX); f.write(json.dumps(e) + '\n')
        print('adopted', o, g, 'games, key', k)
    elif a[0] == 'list':
        k = key()[0]
        for e in sorted(entries(), key=lambda e: (e['key'] != k, e['made'])):
            print(f"{'*' if e['key'] == k else ' '} {e['key']} {e['pool_name']:>14} seed {e['seed']:>6} {e['games']:>6} games  {e['made']}  {e['wall_s']} s  {e['out']}")
    else: sys.exit(__doc__)
