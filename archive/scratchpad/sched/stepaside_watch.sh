#!/bin/bash
# step the card fillers aside before the union's arrays grow: q.py set UNION --early 0 once its progress file shows tile sum
# 32624 or lower (18:48, the coordinator: before 32592, where the rise starts; one step of margin), or at 22:00 (20:45: moved from 21:45)
U=math_1124_162718_2422083; F=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/union32848.txt
L=/home/amipo/workspace/Glass-of-water/g2048/runs/q/daemon.log; cd /home/amipo/workspace/Glass-of-water/g2048
while ! grep -q "start $U" $L; do [ "$(date +%H%M)" -ge 2300 ] && { echo "no union start by 23:00"; exit 1; }; sleep 30; done
t0=$(date -d '2026-11-24 18:29:36' +%s); echo "union started, watching $F from $(date +%H:%M)"
while :; do
  # 18:35: progress lines only ("tile sum S, X% of the states"); the header of the file names tile sum 32512 too, and the
  # first watcher stepped aside at once on it
  s=$(grep -oE 'tile sum [0-9]+, [0-9.]+% of the states' $F 2>/dev/null | tail -1 | grep -oE '^tile sum [0-9]+' | grep -oE '[0-9]+$')
  if [ -n "$s" ] && [ "$s" -le 32624 ]; then why="tile sum $s"; break; fi
  # 19:25 (Lean's corrected timeline: 0.0046% of the states a second, 32592 at about 22:15): the time fallback is 21:45, as q.py's --earlyuntil
  [ $(date +%s) -ge $(date -d '2026-11-24 22:00' +%s) ] && { why="22:00 without tile sum 32624 (last: ${s:-none})"; break; }
  grep -q "end $U" $L && { echo "union ended before the step aside"; exit 0; }
  sleep 20
done
python3 runs/q.py set $U --early 0 > /dev/null; echo "STEP ASIDE $(date +%H:%M:%S): $why"
