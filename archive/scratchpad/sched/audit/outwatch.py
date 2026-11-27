# outwatch.py [EVERY_S [MIN_S]] (scheduling agent, 2026-11-27): CPU used outside the planner, as it happens.
# The agents' shells, Claude Code and the planner daemon share one cgroup scope; every planner job runs in a scope of its
# own (g2048q-*). So the scope's CPU, less Claude Code's and the daemon's own, is the CPU of commands run without qrun.
# Every EVERY_S seconds (15): when that CPU is MIN_S (4) seconds or more in the window, one line goes to outwatch.log with
# the processes that used it (a dead child's CPU shows in its parent shell, whose command line holds the agent's command).
# Reads /proc only. Stop it with kill PID (the pid is in outwatch.pid).
import os, sys, time, re
EVERY = float(sys.argv[1]) if len(sys.argv) > 1 else 15.0
MIN = float(sys.argv[2]) if len(sys.argv) > 2 else 4.0
D = os.path.dirname(os.path.abspath(__file__)); LOG = D + '/outwatch.log'
G = '/home/amipo/workspace/Glass-of-water/g2048'
S = os.path.dirname(os.path.dirname(D))
HZ = os.sysconf('SC_CLK_TCK')
CG = '/sys/fs/cgroup' + open('/proc/self/cgroup').read().strip().split(':', 2)[2]
INFRA = re.compile(r'^(claude|node|\d+\.\d+\.\d+)$')
open(D + '/outwatch.pid', 'w').write(str(os.getpid()))
def usage():
    for l in open(CG + '/cpu.stat'):
        if l.startswith('usage_usec'): return int(l.split()[1]) / 1e6
    return 0.0
def daemon_pid():
    try: return int(open(G + '/runs/q/daemon.lock').read() or 0)
    except (OSError, ValueError): return 0
def snap():
    out = {}
    try: pids = open(CG + '/cgroup.procs').read().split()
    except OSError: return out
    for p in pids:
        try:
            st = open(f'/proc/{p}/stat').read(); f = st[st.rindex(')') + 2:].split()
            comm = st[st.index('(') + 1:st.rindex(')')]
            cmd = open(f'/proc/{p}/cmdline').read().replace('\0', ' ').strip()
        except (OSError, ValueError): continue
        out[int(p)] = (comm, (int(f[11]) + int(f[12])) / HZ, (int(f[13]) + int(f[14])) / HZ, int(f[1]), cmd)
    return out
def short(c):
    i = c.find('eval ')
    c = c[i + 5:] if i >= 0 else c
    return c.replace(S, '$S').replace('/mnt/steamlibrary/g2048math', '$M').replace(G, '$G')[:260]
u0, s0, t0 = usage(), snap(), time.time(); me = os.getpid()
with open(LOG, 'a') as f: f.write(f"{time.strftime('%m-%d %H:%M:%S')} outwatch {me} starts: scope {CG.split('/')[-1]}, every {EVERY:.0f} s, lines at {MIN:.0f} s of CPU or more\n")
tot = 0.0; th = time.time()
while True:
    time.sleep(EVERY)
    u1, s1, t1 = usage(), snap(), time.time(); dq = daemon_pid()
    infra = 0.0; rows = []
    for p, (comm, cpu, ccpu, pp, cmd) in s1.items():
        o = s0.get(p); d = cpu - (o[1] if o else 0.0); dc = ccpu - (o[2] if o else 0.0)
        if INFRA.match(comm) or p in (dq, me): infra += d; continue
        if d + dc > 0.2: rows.append((d + dc, d, comm, p, cmd))
    other = (u1 - u0) - infra; tot += max(other, 0.0)
    if other >= MIN:
        rows.sort(reverse=True)
        with open(LOG, 'a') as f:
            f.write(f"{time.strftime('%m-%d %H:%M:%S')} {other:.1f} s of CPU outside the planner in {t1 - t0:.0f} s | " + ' || '.join(f"{c} {p}: {a:.1f} s ({b:.1f} own) {short(cmd)}" for a, b, c, p, cmd in rows[:3]) + '\n')
    if t1 - th >= 3600:
        with open(LOG, 'a') as f: f.write(f"{time.strftime('%m-%d %H:%M:%S')} hour total: {tot:.0f} s of CPU outside the planner ({tot / (t1 - th) * 100:.1f}% of one core)\n")
        tot = 0.0; th = t1
    u0, s0, t0 = u1, s1, t1
