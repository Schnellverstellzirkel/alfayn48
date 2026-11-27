# scan agent transcripts for Bash calls that ran runs/qrun.sh; keep (epoch, agent, id, command); then their results
import json, os, sys, glob, datetime, pickle
P = '/home/amipo/.claude/projects/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9'
files = glob.glob(P + '/subagents/*.jsonl') + glob.glob(P + '/*.jsonl')
calls = {}; 
for f in files:
    ag = os.path.basename(f).split('.')[0]
    with open(f, errors='replace') as fh:
        for l in fh:
            if 'qrun' not in l: continue
            try: m = json.loads(l)
            except Exception: continue
            ts = m.get('timestamp')
            c = (m.get('message') or {}).get('content')
            if not isinstance(c, list) or not ts: continue
            t = datetime.datetime.fromisoformat(ts.replace('Z', '+00:00')).timestamp()
            for it in c:
                if isinstance(it, dict) and it.get('type') == 'tool_use' and it.get('name') == 'Bash':
                    cmd = (it.get('input') or {}).get('command', '')
                    if 'qrun' in cmd: calls[it['id']] = dict(t=t, ag=ag, cmd=cmd, f=f)
ids = set(calls)
for f in set(c['f'] for c in calls.values()):
    with open(f, errors='replace') as fh:
        for l in fh:
            if 'tool_result' not in l or 'toolu_' not in l: continue
            try: m = json.loads(l)
            except Exception: continue
            c = (m.get('message') or {}).get('content')
            if not isinstance(c, list): continue
            for it in c:
                if isinstance(it, dict) and it.get('type') == 'tool_result' and it.get('tool_use_id') in ids:
                    r = it.get('content')
                    if isinstance(r, list): r = '\n'.join(x.get('text', '') for x in r if isinstance(x, dict))
                    calls[it['tool_use_id']]['res'] = r or ''
pickle.dump(calls, open(os.path.dirname(__file__) + '/calls.pkl', 'wb'))
print(len(calls), 'qrun calls,', sum(1 for c in calls.values() if 'res' in c), 'with results')
