# yieldseed.py (architecture agent 2026-11-27 15:20, coordinator 15:1x): while the luck_v43d seed proof (v43dseed.sh) runs, a job of 10 GB or
# more that is queued and waits on memory or on the heavy guard (Lean's u8x and option 3 solve, 12 to 14 GB) makes it yield: the seed job is
# cancelled at its next chunk boundary (the next "v43dseed: chunk" line), then resumed (the script keeps finished chunks) once that job has
# ended. Ends when the proof prints "v43dseed: done", or when the seed job ends without it and nothing waits.
import json, subprocess, time
A = "/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv"
REPO = "/home/amipo/workspace/Glass-of-water/g2048"
LOG = f"{A}/v43dseed.txt"
RESUME = (f"setsid nohup runs/qrun.sh speed 1 6 --gpu 900 --gshared f94:5800 --shared f94:6 --value 55 --est 5000 "
          f"-- bash {A}/v43dseed.sh >> {LOG} 2>&1 < /dev/null &")
def say(m): print(time.strftime("%H:%M:%S"), m, flush=True)
def jobs():
    try: return json.load(open(f"{REPO}/runs/q/jobs.json"))
    except Exception: return []
def status():
    return subprocess.run(["python3", "runs/q.py", "status"], cwd=REPO, capture_output=True, text=True).stdout
def chunks(): return sum(1 for l in open(LOG) if l.startswith("v43dseed: chunk"))
def done(): return any(l.startswith("v43dseed: done") for l in open(LOG))
def mine(): return [j["name"] for j in jobs() if j.get("state") in ("running", "queued") and "v43dseed.sh" in " ".join(j.get("cmd") or [])]
def big_waiting():
    st = status(); out = []
    for j in jobs():
        if j.get("state") == "queued" and (j.get("ram") or 0) >= 10:
            line = next((l for l in st.splitlines() if l.strip().startswith(j["name"])), "")
            if "waits: memory" in line or "waits: heavy" in line: out.append(j["name"])
    return out
def state(name): return next((j.get("state") for j in jobs() if j.get("name") == name), None)
say("watching")
while not done():
    me, big = mine(), big_waiting()
    if not me:
        if not big: say("the seed job ended without done and nothing waits: stop watching"); break
        time.sleep(30); continue
    if big:
        say(f"{big[0]} waits on memory beside {me[0]}: stopping it at the next chunk boundary")
        n0 = chunks()
        while chunks() <= n0 and mine() and not done(): time.sleep(2)
        if done(): break
        for m in mine(): subprocess.run(["python3", "runs/q.py", "cancel", m], cwd=REPO, capture_output=True)
        say(f"stopped after: {open(LOG).read().splitlines()[-1][:110]}")
        time.sleep(60)
        while state(big[0]) in ("queued", "running"): time.sleep(60)
        say(f"{big[0]} is {state(big[0])}: resuming the seed proof")
        time.sleep(30)
        subprocess.run(RESUME, shell=True, cwd=REPO, env={k: v for k, v in __import__("os").environ.items() if not k.startswith(("G2048_", "PLAYER_"))})
        time.sleep(60)
    time.sleep(30)
if done(): say("the seed proof is done: " + [l for l in open(LOG) if l.startswith("v43dseed: done")][-1].strip())
