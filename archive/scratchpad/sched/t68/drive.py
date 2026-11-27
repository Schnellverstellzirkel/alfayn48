# 2026-11-27 scheduling agent: cand68 on dummy jobs in a test state directory, with a daemon restart while jobs run.
# usage: python3 drive.py CANDIDATE   (a fresh directory q_HHMMSS next to this file; the live planner is not touched)
import os, subprocess, sys, time, json
cand = os.path.abspath(sys.argv[1]); D = os.path.dirname(os.path.abspath(__file__))
G = '/home/amipo/workspace/Glass-of-water/g2048'
T = f"{D}/q_{time.strftime('%H%M%S')}"; os.makedirs(T)
env = {k: v for k, v in os.environ.items() if not k.startswith(('G2048_', 'PLAYER_'))}
env.update(G2048_Q=T, G2048_QPY=cand, G2048_Q_SHORT='5', QRUN_STREAM='0')
def daemon_pid():
    for _ in range(50):
        try:
            p = int(open(T + '/daemon.lock').read().strip() or 0)
            if p and os.path.exists(f'/proc/{p}'): return p
        except (OSError, ValueError): pass
        time.sleep(0.2)
    sys.exit('no test daemon')
def start():
    subprocess.run(['python3', cand, 'start'], env=env, cwd=G, capture_output=True); return daemon_pid()
pid = start(); print('test daemon', pid)
jobs = {'A_exit7': ['bash', '-c', 'exit 7'], 'B_term': ['bash', '-c', 'kill -TERM $$'], 'E_ok': ['true'],
        'C_restart_exit5': ['bash', '-c', 'sleep 25; exit 5'], 'D_restart_stopped': ['bash', '-c', 'sleep 40'],
        'F_short_lane': ['bash', '-c', 'sleep 60']}
q = {}
for n, c in jobs.items():
    extra = ['--short'] if n.startswith('F') else []
    q[n] = subprocess.Popen(['bash', 'runs/qrun.sh', 'tst', '1', '0.5', *extra, '--', *c], env=env, cwd=G, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    time.sleep(0.5)
time.sleep(6)
os.kill(pid, 15); time.sleep(2); print('test daemon killed:', not os.path.exists(f'/proc/{pid}'))
pid = start(); print('test daemon restarted', pid)
time.sleep(3)
J = {j['name']: j for j in json.load(open(T + '/jobs.json')) if isinstance(j, dict)}
dj = next(j for j in J.values() if j['cmd'] == jobs['D_restart_stopped'])
subprocess.run(['systemctl', '--user', 'stop', dj['unit'] + '.scope'], capture_output=True)
print('stopped the scope of D by hand:', dj['unit'])
for n, p in q.items():
    try: out, _ = p.communicate(timeout=90)
    except subprocess.TimeoutExpired: p.kill(); out = 'TIMEOUT'
    print(f"{n}: qrun exit {p.returncode}")
time.sleep(1)
for l in open(T + '/daemon.log'):
    if ' end ' in l or 'FAILED' in l or 'daemon' in l: print('  log:', l.rstrip()[:200])
J = {j['name']: j for j in json.load(open(T + '/jobs.json')) if isinstance(j, dict)}
for j in J.values(): print(f"  job {j['cmd'][-1][:22]:22} state {j['state']:9} code {j.get('code')} note {j.get('note')}")
print('codes left:', os.listdir(T + '/codes'))
os.kill(pid, 15); time.sleep(1); print('test daemon stopped:', not os.path.exists(f'/proc/{pid}'), 'dir', T)
