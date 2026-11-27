#!/bin/bash
# break on the union start, or on 4+ filler stops in one minute; to 21:00
L=/home/amipo/workspace/Glass-of-water/g2048/runs/q/daemon.log
while [ "$(date +%H%M)" -lt 2100 ]; do
  if grep -q "start math_1124_162718" "$L"; then echo "UNION $(date +%H:%M)"; grep "start math_1124_162718" "$L" | tail -1; exit 0; fi
  m=$(date -d '1 min ago' '+%m-%d %H:%M'); n=$(grep -c "^$m.*is stopped and goes back" "$L")
  if [ "$n" -ge 4 ]; then echo "THRASH $(date +%H:%M) $n stops in a minute"; grep "is stopped and goes back" "$L" | tail -5; exit 0; fi
  sleep 30
done
echo "END 21:00"
