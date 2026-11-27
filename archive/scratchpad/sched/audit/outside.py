# outside.py [HOURS [MIN_S]] (scheduling agent, 2026-11-27): Bash calls of the agents that ran compute without runs/qrun.sh.
# Reads the agents' transcripts: every Bash call since local midnight (or in the last HOURS) that took MIN_S seconds or
# more (default 10) or ran in the background, and that runs a program without qrun in the command or in a script it names
# (three levels deep). Wait loops (until/while ... sleep) are cut out first. The wall time comes from the result's time stamp,
# so a call that also waits reads longer than its compute.
import json, os, sys, glob, datetime, re, time
P = '/home/amipo/.claude/projects/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9'
G = '/home/amipo/workspace/Glass-of-water/g2048'
S = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
AG = {'a82f0abb3d452d9f9': 'tech', 'a61f0c6583c69c688': 'net', 'a05b910d49762990e': 'arch', 'a92581ec5ed749e06': 'sched', 'ab48b84bbe0a9ed2f': 'data', 'a0f624ae09264c0ad': 'lean'}
lt = time.localtime()
t0 = time.mktime((lt.tm_year, lt.tm_mon, lt.tm_mday, 0, 0, 0, 0, 0, -1)) if len(sys.argv) < 2 or sys.argv[1] == '-' else time.time() - float(sys.argv[1]) * 3600
MIN = float(sys.argv[2]) if len(sys.argv) > 2 else 10.0
HEAVY = re.compile(r"(target[_a-z0-9]*/release/\w+|tgt_[a-z0-9]+/release/\w+|/release/\w+|/bin/(luck|repr|blk|chain)\w*|\bcargo +(build|run|test|bench)\b|\blake +build|\bg\+\+ |\bperf +(stat|record))")
PY = re.compile(r"\bpython3? +(-u +)?(?!runs/q\.py)(\S+\.py)\b|\bpython3? +- *<<")
LOOP = re.compile(r"(until|while)\b.*?\bdone\b", re.S)
SLEEP = re.compile(r"\bsleep +[0-9.]+")
def ts(m):
    s = m.get('timestamp')
    return datetime.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp() if s else None
def scripts(text): return [w for w in re.findall(r"[\w/.$~{}-]+\.(?:sh|py)\b", text)]
def has_qrun(text, depth=0, seen=None):
    seen = seen if seen is not None else set()
    if 'qrun' in text or 'q.py add' in text or 'pairtest.sh' in text: return True
    if depth >= 3: return False
    for w in scripts(text):
        w = w.replace('$S', S).replace('${S}', S)
        for f in (w, os.path.join(G, w)):
            if f in seen or not os.path.isfile(f): continue
            seen.add(f)
            try: body = open(f, errors='replace').read()
            except OSError: continue
            if has_qrun(body, depth + 1, seen): return True
    return False
files = [f"{P}/subagents/agent-{a}.jsonl" for a in AG] + [P + '.jsonl']
calls = {}
for f in files:
    if not os.path.exists(f): continue
    ag = AG.get(os.path.basename(f).split('.')[0].replace('agent-', ''), 'main')
    with open(f, errors='replace') as fh:
        for l in fh:
            if '"tool_use"' not in l and '"tool_result"' not in l: continue
            try: m = json.loads(l)
            except Exception: continue
            t = ts(m)
            if not t or t < t0: continue
            c = (m.get('message') or {}).get('content')
            if not isinstance(c, list): continue
            for it in c:
                if not isinstance(it, dict): continue
                if it.get('type') == 'tool_use' and it.get('name') == 'Bash':
                    inp = it.get('input') or {}
                    calls[it['id']] = dict(t=t, ag=ag, cmd=inp.get('command', ''), bg=bool(inp.get('run_in_background')))
                elif it.get('type') == 'tool_result' and it.get('tool_use_id') in calls:
                    calls[it['tool_use_id']]['t1'] = t
def short(s): return s.replace(S, '$S').replace('/mnt/steamlibrary/g2048math', '$M').replace(G, '$G').replace('\n', ' ; ')
rows = []; waits = 0; viaq = 0
for c in calls.values():
    cmd = c['cmd']; d = c.get('t1', c['t']) - c['t']
    if not (c['bg'] or d >= MIN): continue
    if has_qrun(cmd): viaq += 1; continue
    body = SLEEP.sub('', LOOP.sub('', cmd)); waited = body != cmd
    h = HEAVY.search(body); p = PY.search(body)
    sc = [w for w in scripts(body) if w.endswith('.sh')]
    if not (h or p or sc): waits += waited; continue
    kind = 'binary' if h else 'python' if p else 'script'
    if c['ag'] == 'sched': continue
    rows.append((c['t'], c['ag'], d, c['bg'], waited, kind, (h or p).group(0) if (h or p) else sc[0], cmd))
print(f"{len(calls)} Bash calls since {time.strftime('%m-%d %H:%M', time.localtime(t0))}: {viaq} long or background calls go through qrun, {waits} are waits only, {len(rows)} run a program without qrun")
W = int(os.environ.get('W', 230))
for t, ag, d, bg, waited, kind, prog, cmd in sorted(rows):
    print(f"{time.strftime('%H:%M:%S', time.localtime(t))} {ag:5s} {'  bg   ' if bg else f'{d:5.0f} s'}{' +wait' if waited else '      '} {kind:6s} {short(prog)[:44]:44s} | {short(cmd)[:W]}")
