#!/usr/bin/env python3
"""runs/seqarm.py (architecture agent, 2026-11-23): a group-sequential paired arm against a finished base run.

The arm is played in LOOKS equal chunks of games with luck --first (the chunks concatenated are one run, byte for byte). After each
chunk, luckfit --pair reads base against the arm's games so far, and the design decides:
  gain    z >= c_k          (O'Brien-Fleming bounds, two-sided alpha 0.05, 4 looks: 4.049 2.863 2.337 2.024)
  harm    z <= -c_k
  futile  looks 1 to K-1: conditional power at the design effect DELTA (percentage points) under BETA_STOP (default 0.10)
  go on   otherwise; after the last look the read is the full one.
Futility is non-binding: an early stop frees the machine and closes nothing. The design line is printed (and goes to the log)
before the first game. The column is the luck-adjusted one, or plain (--plain) when luckfit warns that the two arms read luck
through different searches.

  python3 runs/seqarm.py --base BASE.out --games 5000 --seed 51 --pool POOL --out PREFIX [--looks 4] [--delta 0.5] [--plain]
         [--futility 0.10] [--precheck] [--env K=V ...] -- [extra player.sh arguments, such as --follow T:O:LO]
The base may be longer than GAMES (luckfit pairs line by line and reads the shorter length); a base from runs/sched/bases.py find
POOL SEED GAMES works. In the extra arguments {k} becomes the chunk number (a --srclog or --trace path per chunk). --precheck plays 16 games of PLAYER_BIN without the arm's env first and stops unless they equal the base's. Before chunk 2 a 1-game
probe at --first J must equal game J of chunk 1, so a binary that ignores --first (built before it) stops the run (exit 3).
Writes PREFIX.k.out for each chunk, PREFIX.out (the chunks so far, concatenated) and PREFIX.seq (one line per look).
Exit status 0 always; the decision is the last line of PREFIX.seq: "decision: gain|harm|futile|full".
"""
import argparse, math, os, re, subprocess, sys, time
OBF = {4: [4.049, 2.863, 2.337, 2.024]}   # two-sided alpha 0.05 (classic O'Brien-Fleming: 2.024 x sqrt(K / k), equal looks)
def Phi(x): return 0.5 * (1 + math.erf(x / math.sqrt(2)))
ap = argparse.ArgumentParser(); ap.add_argument("--base", required=True); ap.add_argument("--games", type=int, required=True)
ap.add_argument("--seed", type=int, required=True); ap.add_argument("--pool", required=True); ap.add_argument("--out", required=True)
ap.add_argument("--looks", type=int, default=4); ap.add_argument("--delta", type=float, default=0.5); ap.add_argument("--plain", action="store_true")
ap.add_argument("--futility", type=float, default=0.10); ap.add_argument("--precheck", action="store_true"); ap.add_argument("--env", action="append", default=[]); ap.add_argument("extra", nargs="*")
a = ap.parse_args(); K = a.looks; c = OBF[K]; G = a.games; assert G % K == 0, "GAMES must divide into LOOKS equal chunks"
col = "plain" if a.plain else "luck-adjusted"; os.makedirs(os.path.dirname(os.path.abspath(a.out)), exist_ok=True); seqf = open(a.out + ".seq", "a")
def say(s): print(s, flush=True); seqf.write(s + "\n"); seqf.flush()
say(f"design {time.strftime('%H:%M')}: {G} pairs in {K} looks, base {a.base}, seed {a.seed}, pool {a.pool}, env {' '.join(a.env) or '-'}, extra {' '.join(a.extra) or '-'}; "
    f"column {col}; bounds +-{' '.join(map(str, c))} (two-sided alpha 0.05); futility CP < {a.futility} at delta {a.delta:+.2f} points (power target 0.8 not checked here)")
env = dict(os.environ); env.update(kv.split("=", 1) for kv in a.env); n = G // K; root = os.path.dirname(os.path.abspath(__file__)) + "/.."
# the binary against the base: 16 games without the arm's env, the same extra arguments (so --follow too), must equal the base's first 16
# lines, or the arm would read a change of binary as its own effect (bases of runs/sched/bases.py were played by another build)
if a.precheck:
    pc = a.out + ".pre.out"; base_env = dict(os.environ)
    subprocess.run(["bash", "runs/player.sh", "16", str(a.seed), pc, a.pool] + [x.replace("{k}", "pre") for x in a.extra], cwd=root, env=base_env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    same = os.path.exists(pc) and open(pc).read() == "".join(open(a.base).readlines()[:16])
    say(f"precheck: 16 games of this binary without the arm {'equal' if same else 'DIFFER FROM'} the base's first 16")
    if not same: say("decision: none (precheck failed)"); sys.exit(0)
# --first probe (coordinator 2026-11-24 01:39): a binary built before luck --first ignores the flag, so chunk 2 would replay games 0 on
# and the precheck would still pass. Before any chunk after the first: 1 game at --first J (J = 3, or n - 1 when chunks are smaller)
# with the arm's env must equal line J + 1 of chunk 1 and differ from its line 1. Anything else stops the run loudly.
def probe():
    c0 = open(f"{a.out}.0.out").readlines(); J = min(3, n - 1); pr = a.out + ".probe.out"
    r = subprocess.run(["bash", "runs/player.sh", "1", str(a.seed), pr, a.pool, "--first", str(J)] + [x.replace("{k}", "probe") for x in a.extra], cwd=root, env=env,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    got = open(pr).readlines() if os.path.exists(pr) else []
    if r.returncode != 0 or got != [c0[J]] or (c0[J] == c0[0]):
        why = "it replays game 0 (the binary ignores --first: built before it)" if got == [c0[0]] else f"exit {r.returncode}, {len(got)} lines, not game {J} of chunk 1"
        say(f"FIRST PROBE FAILED: 1 game at --first {J}: {why}. PLAYER_BIN={env.get('PLAYER_BIN', '(player.conf default)')}")
        say("decision: none (--first probe failed)"); sys.exit(3)
    say(f"first probe: 1 game at --first {J} equals game {J} of chunk 1 (the binary honours --first)")
for k in range(K):
    part = f"{a.out}.{k}.out"
    if k == 1:
        if n < 2: say("decision: none (chunks of 1 game cannot be probed for --first)"); sys.exit(3)
        probe()
    if not (os.path.exists(part) and sum(1 for _ in open(part)) == n):
        r = subprocess.run(["bash", "runs/player.sh", str(n), str(a.seed), part, a.pool, "--first", str(k * n)] + [x.replace("{k}", str(k)) for x in a.extra], cwd=root, env=env,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if r.returncode != 0 or sum(1 for _ in open(part)) != n: say(f"look {k + 1}: the chunk failed (exit {r.returncode})"); sys.exit(0)
    with open(a.out + ".out", "w") as o:
        for j in range(k + 1): o.write(open(f"{a.out}.{j}.out").read())
    m = (k + 1) * n; t = m / G
    txt = subprocess.run(["python3", "runs/luckfit.py", a.base, "--pair", a.out + ".out"], cwd=root, capture_output=True, text=True).stdout
    lines = [l for l in txt.splitlines() if re.match(r"^\d+ pairs \|", l)]
    if not lines: say(f"look {k + 1}: luckfit gave no pair line"); sys.exit(0)
    L = lines[-1]; mo = re.search(r"luck-adjusted ([+-]?\d+\.\d+) \+- (\d+\.\d+)", L) if not a.plain else re.search(r"plain ([+-]?\d+\.\d+) \+- (\d+\.\d+)", L)
    d, se = float(mo.group(1)), float(mo.group(2)); z = d / se if se > 0 else 0.0
    seN = se * math.sqrt(t); th = a.delta / seN if seN > 0 else 0.0
    cp = 1 - Phi((c[-1] - z * math.sqrt(t) - th * (1 - t)) / math.sqrt(1 - t)) if k < K - 1 else float("nan")
    warn = " | luckfit warns: different searches, use --plain" if "WARNING" in txt and not a.plain else ""
    say(f"look {k + 1} {time.strftime('%H:%M')}: {m} pairs, {col} {d:+.2f} +- {se:.2f}, z {z:+.2f} against +-{c[k]}, CP(delta) {cp:.2f} | {L.strip()[:200]}{warn}")
    if z >= c[k]: say("decision: gain"); break
    if z <= -c[k]: say("decision: harm"); break
    if k < K - 1 and cp < a.futility: say("decision: futile"); break
else: say("decision: full")
