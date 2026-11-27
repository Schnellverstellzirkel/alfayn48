# 2026-11-26 20:50 scheduling agent: read-only watcher after the 20:46 restart. Exits (and prints why) on a planner fault:
#  - the daemon is gone, or the daemon log shows "a plan failed"
#  - a queued card client has waited CORE_WAIT s on cores (or on a cores-first job) while the card ran under CARD_LOW
#  - any card job has been queued CARD_Q s while the card's mean over that time was under CARD_LOW
# One line a minute goes to the log file (time, card %, queued card jobs and their waits).
import json, os, subprocess, sys, time
G = '/home/amipo/workspace/Glass-of-water/g2048'; LOG = os.path.dirname(os.path.abspath(__file__)) + '/cardwatch.log'
PID, CORE_WAIT, CARD_Q, CARD_LOW = int(sys.argv[1]), 180.0, 600.0, 70.0
dl = open(G + '/runs/q/daemon.log'); dl.seek(0, 2)
util = []   # (t, card %)
since = {}  # job name -> (first seen waiting on cores, ...)
qsince = {}
last_line = 0
def card():
    try: return float(subprocess.run(['nvidia-smi', '--query-gpu=utilization.gpu', '--format=csv,noheader,nounits'], capture_output=True, text=True, timeout=10).stdout.split()[0])
    except Exception: return None
def fault(msg):
    print(time.strftime('%H:%M:%S'), 'FAULT:', msg, flush=True)
    with open(LOG, 'a') as f: f.write(time.strftime('%H:%M:%S') + ' FAULT: ' + msg + '\n')
    sys.exit(0)
while True:
    t = time.time()
    if not os.path.exists(f'/proc/{PID}'): fault(f'the daemon {PID} is gone')
    for l in dl.readlines():
        if 'a plan failed' in l or 'Traceback' in l: fault('daemon log: ' + l.strip()[:200])
    u = card()
    if u is not None: util.append((t, u))
    util = [(a, b) for a, b in util if t - a <= max(CARD_Q, CORE_WAIT) + 60]
    mean = lambda w: (sum(b for a, b in util if t - a <= w) / max(1, sum(1 for a, b in util if t - a <= w)))
    try: J = [j for j in json.load(open(G + '/runs/q/jobs.json')) if isinstance(j, dict)]
    except Exception: time.sleep(5); continue
    cq = [j for j in J if j['state'] == 'queued' and j.get('gpu', 0) > 0]
    names = {j['name'] for j in cq}
    for n in list(since):
        if n not in names: since.pop(n)
    for n in list(qsince):
        if n not in names: qsince.pop(n)
    for j in cq:
        w = j.get('wait') or ''
        qsince.setdefault(j['name'], t)
        if j.get('gshared') and (w.startswith('cores') or 'for cores and goes first' in w): since.setdefault(j['name'], t)
        else: since.pop(j['name'], None)
        if j['name'] in since and t - since[j['name']] >= CORE_WAIT and mean(CORE_WAIT) < CARD_LOW:
            fault(f"card client {j['name']} (value {j['value']}) has waited {t - since[j['name']]:.0f} s on cores, card {mean(CORE_WAIT):.0f}% over that time: {w[:150]}")
        if not j.get('filler') and not j.get('yields') and t - qsince[j['name']] >= CARD_Q and mean(CARD_Q) < CARD_LOW and t - util[0][0] >= CARD_Q - 30:   # 21:30: a filler that yields waits by design
            fault(f"card job {j['name']} (value {j['value']}) queued {t - qsince[j['name']]:.0f} s, card {mean(CARD_Q):.0f}% over that time: {w[:150]}")
    if t - last_line >= 60:
        last_line = t
        run = [j for j in J if j['state'] == 'running' and j.get('gpu', 0) > 0]
        with open(LOG, 'a') as f:
            f.write(f"{time.strftime('%H:%M:%S')} card {u}% (1 min {mean(60):.0f}%) | running card {[(j['name'][:22], j['value'], j['corelist'] or j.get('idle_cpus')) for j in run]} | queued card {[(j['name'][:22], j['value'], (j.get('wait') or '')[:40]) for j in cq]}\n")
    time.sleep(15)
