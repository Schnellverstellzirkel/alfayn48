#!/bin/bash
# runs/sched/qdeploy.sh CANDIDATE [--accept] (scheduling agent, 2026-11-24): the only way a new q.py replaces the live one.
# 1. runs/sched/qdry.py CANDIDATE: one dry plan of each on a copy of the live state, start probes included, diff printed.
#    Exit 0 (same plan) deploys. Exit 1 (a different plan) deploys only with --accept, after reading the diff.
#    Exit 2 (a plan failed) or 3 (does not compile) never deploys.
# 2. Backs up the live file to runs/q/qpy_backups/q.py.TIME, copies the candidate over it (mode kept), reloads the daemon.
# 3. Watches daemon.log for 60 s: any "a plan failed" rolls back to the backup and reloads again.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 9
C=$1; ACC=$2; [ -f "$C" ] || { echo "qdeploy: no candidate $C"; exit 9; }
python3 runs/sched/qdry.py "$C"; r=$?
case $r in 0) ;; 1) [ "$ACC" = --accept ] || { echo "qdeploy: the plans differ; read the diff and rerun with --accept"; exit 1; } ;; *) echo "qdeploy: refused (dry exit $r)"; exit $r ;; esac
mkdir -p runs/q/qpy_backups; B=runs/q/qpy_backups/q.py.$(date +%m%d_%H%M%S); cp -p runs/q.py $B
cp "$C" runs/q.py.new && chmod --reference=runs/q.py runs/q.py.new && mv runs/q.py.new runs/q.py
n0=$(grep -c "a plan failed" runs/q/daemon.log); python3 runs/q.py reload
for i in $(seq 12); do sleep 5; n=$(grep -c "a plan failed" runs/q/daemon.log)
  if [ "$n" -gt "$n0" ]; then cp -p $B runs/q.py; python3 runs/q.py reload; echo "qdeploy: a plan failed after the deploy; ROLLED BACK to $B"; exit 2; fi; done
echo "qdeploy: deployed $C (backup $B); no failed plan in 60 s; last starts:"; grep " start " runs/q/daemon.log | tail -2 | cut -c1-140
