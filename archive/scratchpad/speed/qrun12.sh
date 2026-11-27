#!/bin/bash
# runs/qrun.sh ROLE CORES RAM_GB [--membound | --low] [--gpu MIB] [--value V] [--timed] [--yield] [--short | --quiet] -- COMMAND ARGS...
# Run one command through the planner (runs/q.py) and wait for it. The planner pins the job to its cpus, sets
# RAYON_NUM_THREADS, caps its memory, and starts it when its cores, memory and GPU memory are free. The command's
# output (stdout and stderr) is printed at the end and qrun exits with the command's exit code. ROLE (tech, net or
# speed) is the prefix of the job name and its kind in the ledger: `python3 runs/q.py status` shows who holds what.
#
# RULES (three agents share 8 cores, 30 GB and one GPU since 2026-11-17)
# 1. Every run goes through here. Going through costs about 0.2 s when the job can start (it was 4 to 14 s).
# 2. Normal lane (no flag): whole cores of your own, oldest job first, BOTH THREADS of every core (since 2026-11-18
#    12:40; --smt is still accepted and changes nothing). A job that is bound by memory latency (the search of the
#    big network, a measurement of one thread alone) says --membound: one thread per core, RAYON_NUM_THREADS = CORES.
#    The second threads of its cores are then lent: a short job takes them first, and a job with --low runs on them
#    only (CORES is then a count of threads; no core of its own, no time limit, lowest priority; it waits until
#    enough of them are idle). Ask for 4 cores at most while the other agents work: two such jobs fit side by side. A
#    wider request waits for the others to end, and after 2 minutes of waiting it goes first: no later job takes
#    cores before it has started.
# 3. Fast lane (--short): for runs under 45 s on at most 2 cores (`runs/qrun.sh ROLE 2 1 --short -- CMD` gives
#    4 threads). It starts at once even when every core is given out: it then shares the cores of the largest running
#    job. It is killed at 45 s (exit code 124). At most 2 short jobs run at a time. Use it for checks and small
#    counts, not for chains of runs: a chain belongs in one normal job.
# 4. Benchmark window (--quiet): the job gets the whole machine (16 threads) and EVERY OTHER JOB IS FROZEN until it
#    ends. At most 120 s (then it is killed, exit code 124), at most one window per 20 minutes. The frozen jobs are
#    always resumed: when the job ends, when qrun is interrupted (trap below), when the daemon stops or starts, and by
#    a watchdog process 130 s after the freeze whatever happens. For speed measurements only.
# 5. A job may therefore stand still for up to 2 minutes in 20. Its results do not change. Wall-clock times printed
#    by a job can include that pause: for a speed number use CPU time (`/usr/bin/time -f %U`), instructions
#    (`perf stat -e instructions:u`), or a benchmark window.
#    Cores on loan (2026-11-18): when a role holds no core and one of its jobs has waited 5 minutes for cores, the
#    planner lends it cores of the running jobs of the role that holds the most. The lender keeps at least two
#    thirds of its cores (half for a 2-core job), runs slower for that time and gets its cores back when the
#    borrower ends. Jobs with the GPU never lend. A job that measures wall time and must not lend: add --timed.
#    Floors and the GPU (2026-11-19): every role has a floor of cores (net 6, tech 1, speed 1). Cores above a floor
#    are used by whoever asks, but a queued job whose role is under its floor takes them back after 30 s, and a
#    queued job that asks for the GPU while the GPU has room takes its core at once. The cores come from the jobs
#    of the roles above their floor (lowest value first), for a GPU job also from its own role. A job that gives
#    cores is pinned to fewer (a job of one core shares the cores of another job of its role) and gets them back
#    when cores are free and nobody waits. So a wide job above your floor may run on fewer cores for a while: for
#    a speed number use CPU time. Jobs with the GPU and jobs with --timed give nothing.
#    The system disk (2026-11-19, after / was full and the daemon died): the scratch folders live on /. The first
#    line of `python3 runs/q.py status` shows the free space of / and of the data disk; no job starts while / has
#    under 30 GB free (the reason names the largest scratch directories), and a line names every scratch directory
#    above 40 GB. Delete the files of your closed runs. If the first line starts with DAEMON DOWN, nothing starts:
#    any role runs `python3 runs/q.py start` (the daemon takes the running jobs back).
#    The GPU (2026-11-19): the memory a started job declared with --gpu and has not taken yet counts as taken, so
#    two jobs that each need most of the card never start together. The planner reads what each job really holds
#    (status: "[GPU: declared X, holds Y MiB]") and warns in runs/q/daemon.log above a 10% excess.
#    --yield (2026-11-19): for restartable work (checks, timings) that must never keep a GPU job waiting for
#    memory. Such a job leaves room in the memory budget for the GPU job of another role that is queued or ended
#    in the last 30 minutes, and when a queued GPU job still waits for memory the planner stops the yielding job
#    and puts it back in the queue (it starts again from the beginning; qrun keeps waiting for it).
# 6. Never run two jobs above 4 GB of memory at once. Declare the GPU memory you use (--gpu MIB).
# 7. Never write a script in place while it may be running (this file, runs/*.sh): write a new file and `mv` it
#    over the old one. A running bash reads its script as it goes (the incident of 2026-11-17 21:12 in SPEED.md).
# Planner changes: `python3 runs/q.py reload` after an edit of runs/q.py (same process, running jobs keep their state).
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
ROLE=$1; CORES=$2; RAM=$3; shift 3; EXTRA=""
while [ $# -gt 0 ] && [ "$1" != "--" ]; do EXTRA="$EXTRA $1"; shift; done; shift
N=${ROLE}_$(date +%m%d_%H%M%S)_$$; O=runs/q/out_$N.txt; D=runs/q/done/$N
python3 runs/q.py add $N --cores $CORES --ram $RAM $EXTRA --mark --out $O --err $O --kind $ROLE -- "$@" > /dev/null || { echo "qrun: the planner refused the job"; exit 2; }
# a benchmark window must close when this script is interrupted: cancelling the job makes the planner resume the others
case " $EXTRA " in *" --quiet "*) trap 'python3 runs/q.py cancel $N > /dev/null 2>&1' INT TERM HUP;; esac
n=0; until [ -e $D ]; do if [ $n -lt 100 ]; then sleep 0.1; else sleep 0.5; fi; n=$((n+1)); done
C=$(cat $D); cat $O; rm -f $O $D; exit $C
