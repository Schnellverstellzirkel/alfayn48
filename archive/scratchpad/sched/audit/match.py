import json, pickle, re, os, time
D = os.path.dirname(os.path.abspath(__file__)); S = os.path.dirname(os.path.dirname(D))
calls = pickle.load(open(D + '/calls.pkl', 'rb'))
J = {j['name']: j for j in json.load(open('/home/amipo/workspace/Glass-of-water/g2048/runs/q/jobs.json')) if isinstance(j, dict)}
C = json.load(open(S + '/sched/audit_classes.json'))
names = C['c1'] + [n for n in C['c2'] if J[n].get('mark')] + ['data_1124_012337_1578527', 'pre16rel', 'speed_prof2', 'net_1123_183730_947876']
AG = {'a82f0abb3d452d9f9': 'tech', 'a61f0c6583c69c688': 'net', 'a05b910d49762990e': 'arch', 'a92581ec5ed749e06': 'sched', 'ab48b84bbe0a9ed2f': 'data', 'a0f624ae09264c0ad': 'lean'}
ERR = re.compile(r"panicked|Traceback|CUDA error|command not found|No such file|Segmentation|core dumped|Killed|error[:\[]|Error|failed|cannot|usage|Usage|exit code|exit [1-9]")
def tok(j):
    for x in j['cmd']:
        if '=' in x.split('/')[0] or x in ('env', 'bash', 'sh', 'python3', '-c', '-u', 'nice', '/usr/bin/time', 'time', '-f'): continue
        return os.path.basename(x.split()[0]) if x.strip() else None
out = []
for n in names:
    j = J[n]; t0 = j.get('started') or j.get('added'); tk = tok(j)
    # the qrun pid in the name: the agent command started qrun at the name's time stamp
    m = re.search(r'_(\d{4})_(\d{6})_\d+$', n)
    tq = time.mktime(time.strptime('2026' + m.group(1) + m.group(2), '%Y%m%d%H%M%S')) if m else t0
    cand = [c for c in calls.values() if tq - 120 <= c['t'] <= tq + 30 and tk and tk in c['cmd']]
    cand.sort(key=lambda c: abs(c['t'] - tq))
    if not cand: out.append((n, tk, None)); continue
    c = cand[0]; r = c.get('res', '')
    errs = [l.strip()[:150] for l in r.splitlines() if ERR.search(l)][:3]
    chain = bool(re.search(r'qrun\.sh[^\n]*?(&&|\|\||; *if |\$\?)', c['cmd'])) or 'set -e' in c['cmd']
    out.append((n, tk, dict(ag=AG.get(c['ag'], c['ag'][:6]), dt=round(c['t'] - tq), chain=chain, bg='&' in c['cmd'] and 'nohup' in c['cmd'], errs=errs, res=r[-300:].replace('\n', ' | '), cmd=c['cmd'][:200])))
pickle.dump(out, open(D + '/match.pkl', 'wb'))
for n, tk, c in out:
    if c is None: print(n, tk, 'NO CALL FOUND'); continue
    print(n, tk, c['ag'], 'dt', c['dt'], 'chain' if c['chain'] else '', 'bg' if c['bg'] else '', '| ERR:', c['errs'] if c['errs'] else '-')
