#!/bin/bash
# waits until both mlfill2 clients have played for an hour together (or one ends), then prints the first-hour numbers
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net
until grep -q "card check" $N/mlfill2a.log 2>/dev/null && grep -q "card check" $N/mlfill2b.log 2>/dev/null; do
  grep -q "DIFFERENT\|keeper stops" $N/mlfill2a.log $N/mlfill2b.log $N/mlfill2_keep.log 2>/dev/null && { echo "stopped: DIFFERENT"; exit 1; }; sleep 60; done
t0=$(date +%s); echo "both clients past their card check at $(date +%H:%M)"
while [ $(( $(date +%s) - t0 )) -lt 3600 ]; do grep -q "slot exit" $N/mlfill2a.log $N/mlfill2b.log && break; sleep 60; done
echo "window $(date -d @$t0 +%H:%M) to $(date +%H:%M)"; cat $N/mlfill2a.log $N/mlfill2b.log | grep -v "^G2048"
python3 - "$t0" <<'PY'
import sys
t0=int(sys.argv[1]); N='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net'
for g in 'ab':
    r=[l.split() for l in open(f'{N}/mlfill2_{g}.smi') if l.strip()]; r=[(int(x[0]),float(x[1].rstrip(',')),float(x[2])) for x in r if len(x)>=3 and int(x[0])>=t0]
    if r: print(f"group {g} samples {len(r)}: card memory peak {max(m for _,m,_ in r):.0f} MiB, card use mean {sum(u for *_,u in r)/len(r):.0f}%")
PY
