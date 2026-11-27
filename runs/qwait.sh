#!/bin/bash
# runs/qwait.sh [--every S] [--timeout S] [--any] TARGET...   (scheduling agent, 2026-11-21)
# Wait for processes or planner jobs to end. Use this instead of your own pgrep loops: `pgrep -f PATTERN` also
# matches the waiter's own command line, so a waiter that greps for its target never ends or dies by mistake.
#
# TARGET is one of
#   12345            a PID. The waiter reads the process start time once and stops when the PID is gone or belongs to
#                    another process (PID reuse), so a recycled PID never keeps it waiting.
#   NAME or job:ID   a job of runs/q.py (the name qrun printed, for example net_1121_120346_1926054, or its id). The
#                    waiter stops when the job is done, failed or cancelled, and prints its state and exit code.
# All targets must end (default), or the first one with --any. Polls every 5 s (--every). --timeout S gives up after
# S seconds with exit code 124. Exit code: 0 when every job ended done (PIDs count as done, their exit code cannot
# be read), 1 when a job failed or was cancelled, 2 for a bad target, 124 on timeout.
# Examples: runs/qwait.sh 1926054          runs/qwait.sh net_1121_120346_1926054 && echo ok
#           runs/qwait.sh --any --timeout 3600 job:2345 job:2346
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 2
EVERY=5; TMO=0; ANY=0; T=()
while [ $# -gt 0 ]; do case "$1" in
  --every) EVERY=$2; shift 2;; --timeout) TMO=$2; shift 2;; --any) ANY=1; shift;;
  -h|--help) sed -n '2,16p' "$0"; exit 0;; *) T+=("$1"); shift;; esac; done
[ ${#T[@]} -gt 0 ] || { sed -n '2,16p' "$0"; exit 2; }
Q=${G2048_Q:-runs/q}
starttime() { local s; s=$(cat /proc/$1/stat 2>/dev/null) || return 1; s=${s##*) }; set -- $s; echo ${20}; }
declare -A ST
for t in "${T[@]}"; do
  if [[ $t =~ ^[0-9]+$ ]]; then ST[$t]=$(starttime $t) || { echo "qwait: no process $t (already ended)"; ST[$t]=gone; }
  fi; done
# state of the planner jobs among the targets: one line "TARGET STATE CODE" each (STATE none when no such job)
jobstate() { python3 - "$Q/jobs.json" "$@" <<'PY'
import json, sys
try: jobs = json.load(open(sys.argv[1]))
except (OSError, ValueError): jobs = None
for t in sys.argv[2:]:
    if jobs is None: print(t, 'unreadable', '-'); continue
    m = [x for x in jobs if (t.startswith('job:') and str(x['id']) == t[4:]) or x['name'] == t]
    x = m[-1] if m else None
    print(t, x['state'] if x else 'none', x.get('code', '-') if x else '-')
PY
}
t0=$(date +%s); bad=0; first=1
while :; do
  left=0; ended=0; J=()
  for t in "${T[@]}"; do
    if [[ $t =~ ^[0-9]+$ ]]; then
      if [ "${ST[$t]}" != gone ] && [ "$(starttime $t)" = "${ST[$t]}" ] && ! grep -q '^State:.*Z' /proc/$t/status 2>/dev/null; then left=$((left+1))
      else [ "${ST[$t]}" != done ] && { echo "qwait: process $t ended at $(date +%T)"; ST[$t]=done; }; ended=$((ended+1)); fi
    else J+=("$t"); fi
  done
  if [ ${#J[@]} -gt 0 ]; then
    while read -r t s c; do
      case $s in
        done|failed|cancelled) [ -z "${ST[$t]}" ] && { echo "qwait: job $t $s (exit $c) at $(date +%T)"; ST[$t]=$s; [ $s = done ] || bad=1; }; ended=$((ended+1));;
        none) echo "qwait: no job named $t in $Q/jobs.json"; exit 2;;
        unreadable) left=$((left+1));;   # the planner renames a new file in place: the next read works
        *) left=$((left+1)); [ $first = 1 ] && echo "qwait: job $t is $s";;
      esac
    done < <(jobstate "${J[@]}")
  fi
  first=0
  [ $left -eq 0 ] && exit $bad
  [ $ANY = 1 ] && [ $ended -gt 0 ] && exit $bad
  [ "$TMO" != 0 ] && [ $(( $(date +%s) - t0 )) -ge "$TMO" ] && { echo "qwait: timeout after $TMO s, $left left"; exit 124; }
  sleep "$EVERY"
done
