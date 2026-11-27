# 2026-11-27 scheduling agent: semantics of the cand68 status wrapper (no planner): exit codes, a signal re-raise, timeout
import subprocess, os, time
D = os.path.dirname(os.path.abspath(__file__))
def wrap(cmd, f):
    return f"{cmd}; c=$?; echo $c > {f}.tmp && mv -f {f}.tmp {f}; [ $c -gt 128 ] && [ $c -lt 160 ] && kill -s $((c-128)) $$; exit $c"
for name, cmd, pre in [('exit7', 'exit 7', []), ('ok', 'true', []), ('term', "bash -c 'kill -TERM $$'", []),
                       ('kill9', "bash -c 'kill -KILL $$'", []), ('timeout', 'sleep 5', ['timeout', '-k', '2', '1'])]:
    f = f"{D}/code_{name}"
    if os.path.exists(f): os.unlink(f)
    t = time.time(); p = subprocess.run(pre + ['bash', '-c', wrap(cmd, f)])
    left = subprocess.run(['pgrep', '-fx', 'sleep 5'], capture_output=True, text=True).stdout.split()
    print(f"{name}: python sees {p.returncode}, file {open(f).read().strip() if os.path.exists(f) else 'none'}, {time.time() - t:.1f} s, sleep left {left}")
