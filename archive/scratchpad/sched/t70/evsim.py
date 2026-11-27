# evsim.py (scheduling agent, 2026-11-27): the planner's own code (any q.py) run on a model machine through an evening.
# Nothing touches the real machine: time, MemAvailable, the card, cgroups, systemd and process starts are faked.
#   from evsim import Sim;  s = Sim('runs/q.py', '17:20'); s.add(...); s.run_until('19:00')
# Model: MemAvailable = BASE less the real memory of running jobs. The card has ROOM MiB for clients beside the f94 server.
# A job ends DUR seconds after its start (a paused filler does not matter here). Memory ramps from R0 to R1 over RAMP s.
import os, sys, json, time, types, shutil, tempfile, subprocess, re
ROOT = '/home/amipo/workspace/Glass-of-water/g2048'
class _Stop(BaseException): pass
class Sim:
    def __init__(self, qpy, clock, base=19.9, room=2037, step=5.0, quiet=False, env=None):
        self.q = tempfile.mkdtemp(prefix='evsim_', dir='/tmp/claude-1000'); os.makedirs(self.q + '/done'); os.makedirs(self.q + '/codes', exist_ok=True)
        json.dump([], open(self.q + '/jobs.json', 'w'))
        shutil.copy(ROOT + '/runs/q/roles.json', self.q + '/roles.json')
        shutil.copy(ROOT + '/runs/q/ledger.jsonl', self.q + '/ledger.jsonl')
        json.dump({}, open(self.q + '/gsrv.json', 'w'))
        lt = time.localtime(); hh, mm = map(int, clock.split(':'))
        self.t = time.mktime((lt.tm_year, lt.tm_mon, lt.tm_mday, hh, mm, 0, 0, 0, -1))
        self.base, self.room, self.step, self.quiet = base, room, step, quiet
        self.jm = {}       # name -> model: dur, r0, r1, ramp, card, cardpeak, mapped
        self.alive = set(); self.log = []; self.events = []; self.hooks = []; self.pidn = 0; self.fds = []
        self.util_fn = None
        os.environ['G2048_Q'] = self.q
        for k, v in (env or {}).items(): os.environ[k] = v
        src = open(qpy).read().replace("if __name__ == '__main__'", "if False")
        m = self.m = types.ModuleType('evsim_q'); m.__file__ = os.path.abspath(qpy)
        sim = self
        class T:   # the time module
            def __getattr__(s, k): return getattr(time, k)
            def time(s): return sim.t
            def sleep(s, x): pass
            def strftime(s, fmt, tup=None): return time.strftime(fmt, tup if tup is not None else time.localtime(sim.t))
        class FakeP:
            def __init__(s, cmd): sim.pidn += 1; s.pid = 800000000 + sim.pidn; s.args = cmd; s.returncode = None
            def poll(s): return None
            def wait(s, timeout=None): return 0
            def communicate(s, *a, **k): return ('', '')
        class SP:
            DEVNULL, STDOUT, PIPE = subprocess.DEVNULL, subprocess.STDOUT, subprocess.PIPE
            CompletedProcess = subprocess.CompletedProcess
            def run(s, cmd, *a, **k):
                sim.srv_cmd(cmd)
                return subprocess.CompletedProcess(cmd, 0, '' if k.get('text') else b'', '' if k.get('text') else b'')
            def Popen(s, cmd, *a, **k):
                sim.srv_cmd(cmd)
                for v in k.values():
                    if hasattr(v, 'close') and not isinstance(v, int):
                        try: v.close()
                        except Exception: pass
                return FakeP(cmd)
        class OSP:
            def __getattr__(s, k): return getattr(os, k)
            def kill(s, *a): pass
            def killpg(s, *a): pass
            def sched_setaffinity(s, *a): pass
            def setpriority(s, *a): pass
            def pipe(s): r, w = os.pipe(); sim.fds += [r, w]; return r, w
            def open(s, *a, **k): fd = os.open(*a, **k); sim.fds.append(fd); return fd
            def wait4(s, *a): raise ChildProcessError()
            def waitid(s, *a): raise ChildProcessError()
            def execv(s, *a): raise _Stop()
        class SIG:
            def __getattr__(s, k): return getattr(__import__('signal'), k)
            def signal(s, *a): pass
            def set_wakeup_fd(s, *a, **k): pass
        class FC:
            def __getattr__(s, k): return getattr(__import__('fcntl'), k)
            def flock(s, *a): pass
        class SEL:
            def select(s, *a, **k): raise _Stop()
        m.__dict__.update(time=T(), subprocess=SP(), os=OSP(), signal=SIG(), fcntl=FC(), select=SEL())
        code = compile(src, m.__file__, 'exec')
        # the module's own imports would overwrite the fakes: run it, then set them again
        g = m.__dict__; exec(code, g)
        g.update(time=T(), subprocess=SP(), os=OSP(), signal=SIG(), fcntl=FC(), select=SEL())
        class Cap:
            def write(s, x): sim.log.append(x)
            def flush(s): pass
        m.SafeOut = lambda f: Cap()
        m.now = lambda: sim.t
        m.mem_avail_gb = lambda: sim.avail()
        m.gpu_now = lambda: sim.card()
        m.gpu_free = lambda: sim.card()[0]
        m.job_pids = lambda job: [job['pid']] if job.get('pid') else []
        self.srv_up = False
        m.gsrv = lambda key: dict(t=sim.t, up=sim.srv_up, pids=[700000001] if sim.srv_up else [], mem=0.2)
        m.cg_read = lambda job: sim.cg(job)
        m.alive = lambda pid: pid in sim.alive
        m.waiter_gone = lambda j: False
        m.card_util = lambda span=600.0: (sim.util(), 600.0)
        for k in ('util_sample', 'scratch_measure', 'wk_sample', 'set_nice', 'thaw_all', 'gflight_seen'): setattr(m, k, lambda *a, **k2: None)
        m.sys_free_gb = lambda: 80.0; m.disk_free_gb = lambda: 70.0
        m.maps_shared = lambda job, key: True; m.rss_file_gb = lambda job: 0.0
        m.role_alarms = lambda jobs: []
        m.tree = lambda pid: [pid]
        m.scope_ctl = lambda x, verb: True
        m.repin = lambda job, log=True: None
    # ---- the machine model
    def jobs(self): return json.load(open(self.q + '/jobs.json'))
    def running(self): return [j for j in self.jobs() if j['state'] == 'running']
    def real(self, j):
        md = self.jm.get(j['name'], {}); age = self.t - j.get('started', self.t)
        r0, r1, ramp = md.get('r0', 0.2), md.get('r1', 0.5), md.get('ramp', 60.0)
        return r0 + (r1 - r0) * min(1.0, age / max(ramp, 1e-9))
    def held(self, j):
        md = self.jm.get(j['name'], {}); age = self.t - j.get('started', self.t)
        if not md.get('card'): return 0
        f = md.get('cardfn'); return int(f(age) if f else md['card']) if age >= 10 else 0
    def avail(self): return self.base - sum(self.real(j) for j in self._run)
    def srv_cmd(self, cmd):
        if isinstance(cmd, (list, tuple)) and len(cmd) > 1 and str(cmd[0]).endswith('gpuw_server.sh') and cmd[1] in ('start', 'stop'): self.srv_up = cmd[1] == 'start'
    def card(self):
        procs = {700000001: 5726} if self.srv_up else {}
        for j in self._run:
            h = self.held(j)
            if h: procs[j['pid']] = h
        return self.room + 5726 - sum(procs.values()), procs or {1: 0}
    def cg(self, job):
        if job['state'] != 'running': return None
        r = self.real(job); md = self.jm.get(job['name'], {}); age = self.t - job.get('started', self.t)
        mapped = md.get('mapped', 0.0) * min(1.0, age / max(md.get('ramp', 60.0), 1e-9))
        ncpu = max(len(job.get('cpus') or []), 1)
        return age * ncpu * md.get('use', 0.9) * (0.0 if job.get('paused') else 1.0), r + mapped, max(r + mapped, md.get('peak0', 0.0)), 0, r + mapped, r
    def util(self):
        if self.util_fn: return self.util_fn(self)
        cl = [j for j in self._run if j.get('gshared') and not j.get('paused')]
        g = sum(1 for j in cl if not j.get('corelist'))   # guests drive the card more slowly
        u = {0: 5.0, 1: 63.0, 2: 93.0}.get(len(cl), 98.0)
        return u * (1 - 0.3 * g / max(len(cl), 1))
    # ---- driving
    def add(self, name, kind, cores, ram, dur=None, value=50, est=0, gpu=0, gshared=None, shared=None, filler=False, r1=None, r0=0.3, ramp=60.0, card=0, cardfn=None, mapped=0.0, cmd=None, env=None, low=False, use=0.9, after=()):
        m = self.m; jobs = self.jobs()
        o = dict(cores=cores, ram=ram, value=value, est=est, gpu=gpu, kind=kind, after=list(after), env=[f'{k}={v}' for k, v in (env or {}).items()])
        if gshared: o['gshared'] = gshared
        if shared: o['shared'] = shared
        if filler: o['filler'] = True
        if low: o['low'] = True
        j = m.new_job(jobs, name, o); j.update(cmd=cmd or ['true'], out='', err='/dev/null', mark=False); j['added'] = self.t
        jobs.append(j); json.dump(jobs, open(self.q + '/jobs.json', 'w'))
        self.jm[name] = dict(dur=dur, r0=r0, r1=r1 if r1 is not None else min(ram, 0.5), ramp=ramp, card=card, cardfn=cardfn, mapped=mapped, use=use)
    def at(self, clock, fn):
        lt = time.localtime(self.t); hh, mm = map(int, clock.split(':'))
        self.events.append((time.mktime((lt.tm_year, lt.tm_mon, lt.tm_mday, hh, mm, 0, 0, 0, -1)), fn))
    def on_end(self, names, fn, delay=0.0):
        """call fn once every job in names has ended (delay seconds later)"""
        self.hooks.append(dict(names=set(names), fn=fn, delay=delay, t=None))
    def state(self, name):
        return next((j for j in self.jobs() if j['name'] == name), None)
    def plan(self):
        self._run = self.running()
        # jobs whose work is done end before the plan
        for j in self._run:
            d = self.jm.get(j['name'], {}).get('dur')
            if d is not None and self.t >= j['started'] + d and j['pid'] in self.alive:
                open(f"{self.q}/codes/{j['id']}", 'w').write('0\n'); self.alive.discard(j['pid'])
        n0 = len(self.log); so, se = sys.stdout, sys.stderr
        try: self.m.daemon()
        except _Stop: pass
        except SystemExit as e: self.log.append(f'SystemExit {e}\n')
        finally: sys.stdout, sys.stderr = so, se
        # a job the planner stopped (requeue or stop) dies in the model too; the next plan records its end
        for j in self.running():
            if (j.get('requeue') or j.get('stopped')) and j.get('pid') in self.alive:
                open(f"{self.q}/codes/{j['id']}", 'w').write('143\n'); self.alive.discard(j['pid'])
        for fd in self.fds:
            try: os.close(fd)
            except OSError: pass
        self.fds = []
        for j in self.running():
            if j.get('pid') and j['pid'] >= 800000000: self.alive.add(j['pid'])
        new = ''.join(self.log[n0:])
        if 'a plan failed' in new: print(new); raise RuntimeError('a plan failed in the model')
        if not self.quiet:
            for l in new.splitlines():
                if re.match(r'\d\d-\d\d \d\d:\d\d:\d\d ', l) and ' daemon ' not in l and not self.skip(l): print(l[6:][:self.width])
    width = 230
    def skip(self, l): return any(k in l for k in (' pin ', 'claim ends', 'reniced'))
    def run_until(self, clock=None, cond=None, maxs=36000):
        lt = time.localtime(self.t)
        if clock: hh, mm = map(int, clock.split(':')); tend = time.mktime((lt.tm_year, lt.tm_mon, lt.tm_mday, hh, mm, 0, 0, 0, -1)); tend += 86400 if tend < self.t - 1 else 0
        else: tend = self.t + maxs
        while self.t < tend:
            for ev in sorted([e for e in self.events if e[0] <= self.t], key=lambda e: e[0]):
                self.events.remove(ev); ev[1](self)
            ended = {j['name'] for j in self.jobs() if j['state'] in ('done', 'failed', 'cancelled')}
            for h in list(self.hooks):
                if h['names'] <= ended:
                    if h['t'] is None: h['t'] = self.t + h['delay']
                    if self.t >= h['t']: self.hooks.remove(h); h['fn'](self)
            self.plan()
            if cond and cond(self): return True
            self.t += self.step
        return False
    def clock(self): return time.strftime('%H:%M:%S', time.localtime(self.t))
    def show(self, title=''):
        js = self.jobs(); self._run = [j for j in js if j['state'] == 'running']
        fr, procs = self.card()
        print(f"-- {self.clock()} {title}| available {self.avail():.1f} GB | card free {fr} MiB | card use {self.util():.0f}%")
        for j in js:
            if j['state'] == 'running':
                tag = 'filler ' if j.get('filler') else ''
                tag += 'PAUSED ' if j.get('paused') else ''
                where = f"cores {j['corelist']}" if j.get('corelist') else f"guest on cpus {j.get('cpus')}"
                print(f"   run   {j['name']:16s} {tag}{where}, value {j['value']:.0f}, real {self.real(j):.1f} GB" + (f", card {self.held(j)} MiB (counted {j.get('gpu_real', '-')})" if j.get('gpu') else '') + f", up {int(self.t - j['started']) // 60} min")
        for j in js:
            if j['state'] == 'queued': print(f"   queue {j['name']:16s} value {j['value']:.0f} {j['cores']} cores {j['ram']:.0f} GB | waits: {(j.get('wait') or '-')[:170]}")
