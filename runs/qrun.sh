#!/bin/bash
# runs/qrun.sh ROLE CORES RAM_GB [--membound | --low] [--gpu MIB] [--value V] [--timed] [--yield] [--shared KEY:GB] [--gshared KEY:MIB] [--short | --quiet] -- COMMAND ARGS...
# Run one command through the planner (runs/q.py) and wait for it. The planner pins the job to its cpus, sets
# RAYON_NUM_THREADS, caps its memory, and starts it when its cores, memory and GPU memory are free. The command's
# output (stdout and stderr) streams to qrun's stdout as the job writes it (since 2026-11-21 14:12; QRUN_STREAM=0 prints it
# at the end as before) and qrun exits with the command's exit code. ROLE (tech, net or
# speed) is the prefix of the job name and its kind in the ledger: `python3 runs/q.py status` shows who holds what.
#
# RULES (three agents share 8 cores, 30 GB and one GPU since 2026-11-17)
# 1. Every run goes through here. Going through costs about 0.2 s when the job can start (it was 4 to 14 s).
#    The caller's G2048_* and PLAYER_* variables are passed to the job (since 2026-11-20). Any other variable needs --env K=V.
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
#    --gshared KEY:MIB (2026-11-23): a client of one shared copy of the network on the card (runs/gpuw_server.sh); --gpu is
#    its own MiB (about 600). Only for a binary built after runs/data_gpushare_fastgpu.patch: an older one ignores
#    G2048_GPUW and uploads its own weights. A client counts at 6800 MiB until it holds its own size after 90 s.
#    Since 2026-11-23 08:20 (the coordinator) every card job goes through the shared server (BIN luck_v23 or later): a card
#    job without --gshared waits while shared clients run. --oldbin marks a frozen arm that needs an older binary and may
#    run without it. A third client of one server starts only while two keep the card under 85%.
#    --shared KEY:GB (2026-11-19): KEY:GB of the declared memory is a network mapped from its shared copy on the data
#    disk (runs/speed_apply_sharednet.py; for example --shared f94:6 for nets/j11_ema_f94.bin). The budget counts it
#    once for all the running jobs with the same KEY.
# 5a. --est SECONDS (2026-11-23, scheduling agent): your guess of the wall time. When a wide job holds the cores it waits
#    for, a job whose guess ends before those cores come free starts in the gap (EASY backfilling). Without --est the
#    planner guesses from the ledger (the same command ran 4 times or more with steady times). Guess high: an overrun
#    delays the wide job.
# 5b. --filler (2026-11-21, scheduling agent): long work that may wait (game batches, d8 runs, background rollouts).
#    It sorts after every other job and starts only when cores are free and nobody else waits for them. When a job
#    that is not a filler waits for cores, the planner pauses fillers (systemctl --user freeze: the processes stop
#    where they are and keep their memory, nothing is lost) and gives their cores away; they resume when cores are free.
#    A paused filler keeps its memory and stays in the budget. Add --yield too ONLY if the work
#    can start again from the beginning (never for d8 games: a stop loses hours): then a job that waits for memory or
#    the GPU also stops it and requeues it.
#    Waiting for a PID or a job: runs/qwait.sh PID|JOBNAME... (never pgrep -f: it matches the waiter itself).
# 6. Never run two jobs above 4 GB of memory at once. Declare the GPU memory you use (--gpu MIB).
#    Enforced by the planner since 2026-11-21 14:00, counted by the declared memory (a job above 4 GB waits while another
#    one runs; the GPU player with --shared f94:6 is such a job). The budget then counts a running job at its measured
#    peak + 1 GB or 20% of it, whichever is smaller, once that peak has not grown for 10 minutes (its cap stays
#    what you declared), 4 GB of real memory stay
#    free at every start, and under 4 GB available fillers are paused and nothing starts.
# 6c. Card drains (2026-11-24, the coordinator's rule). A card job of higher value that waits for card memory makes the
#    lower-value card jobs wait so the card drains for it. The planner drops that hold after 10 min in all with the card
#    under 85%, and the job gets no hold for 2 h. So a measurement whose question can be answered without a drain must run
#    in fewer clients: one client of the usual size (--gpu 600 with --gshared f94) beside the running ones, not three in one
#    job. The card has about 2050 MiB beside the f94 server: three FLIGHT 1024 clients (584 MiB each) fit.
# 7. Never write a script in place while it may be running (this file, runs/*.sh): write a new file and `mv` it
#    over the old one. A running bash reads its script as it goes (the incident of 2026-11-17 21:12 in SPEED.md).
# Planner changes: `python3 runs/q.py reload` after an edit of runs/q.py (same process, running jobs keep their state).
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
ROLE=$1; CORES=$2; RAM=$3; shift 3; EXTRA=""
# the caller's G2048_* and PLAYER_* variables go to the job (2026-11-20, speed agent): the planner starts jobs from its own
# daemon, so before this a bench run as `G2048_X=1 runs/qrun.sh ...` silently ran without G2048_X. Other variables still
# need --env K=V; an explicit --env wins over the copied value.
ENVA=(); while IFS= read -r -d '' kv; do case "$kv" in G2048_*=*|PLAYER_*=*) ENVA+=(--env "$kv");; esac; done < <(env -0)
[ -z "${PYTHONUNBUFFERED+x}" ] && ENVA+=(--env PYTHONUNBUFFERED=1)   # python writes each line at once to the output file (2026-11-21)
while [ $# -gt 0 ] && [ "$1" != "--" ]; do EXTRA="$EXTRA $1"; shift; done; shift
Q=${G2048_Q:-runs/q}; QPY=${G2048_QPY:-runs/q.py}   # G2048_Q, G2048_QPY: another state directory and planner, for tests of the planner (2026-11-21)
N=${ROLE}_$(date +%m%d_%H%M%S)_$$; O=$Q/out_$N.txt; D=$Q/done/$N
python3 $QPY add $N --cores $CORES --ram $RAM "${ENVA[@]}" $EXTRA --mark --out $O --err $O --kind $ROLE -- "$@" > /dev/null || { echo "qrun: the planner refused the job"; exit 2; }
# a benchmark window must close when this script is interrupted: cancelling the job makes the planner resume the others
case " $EXTRA " in *" --quiet "*) trap 'python3 $QPY cancel $N > /dev/null 2>&1' INT TERM HUP;; esac
# the job's output streams to qrun's stdout while it runs (2026-11-21 14:12, after a chunk waiter of the techniques agent saw
# no line until its job ended: qrun printed the file only at the end). Same bytes in the same order as before; QRUN_STREAM=0
# gives the old print-at-the-end.
STREAM=${QRUN_STREAM:-1}; off=0
flush_out() { local sz; sz=$(stat -c %s "$O" 2>/dev/null) || return 0; if [ "$sz" -gt "$off" ]; then tail -c +$((off+1)) "$O" | head -c $((sz-off)); off=$sz; fi; }
n=0; until [ -e $D ]; do [ "$STREAM" = 1 ] && flush_out; if [ $n -lt 100 ]; then sleep 0.1; else sleep 0.5; fi; n=$((n+1)); done
C=$(cat $D); if [ "$STREAM" = 1 ]; then flush_out; else cat $O; fi; rm -f $O $D; exit $C
