# Scheduling agent notes

This file is the scheduling agent's memory. It covers the system that hands out cores, memory, the GPU, disk and agent time on this laptop (8 cores with 2 threads each, 30 GB, one 8 GB RTX 4060 that the user also uses).

## What I own

- `runs/q.py` is the planner daemon and client. Start it with `python3 runs/q.py start`. After an edit, run `python3 runs/q.py reload`. That is the same process, so the jobs stay its children and none is lost.
- `runs/qrun.sh ROLE CORES RAM_GB [flags] -- CMD` submits a job and waits for it. The interface is unchanged since the takeover. `G2048_Q` and `G2048_QPY` point it at a test state directory and a test planner.
- `runs/qwait.sh [--any] [--timeout S] PID|JOBNAME|job:ID...` waits for jobs. It guards PIDs against reuse with the process start time and never greps command lines.
- `runs/q/roles.json` maps each role to its agent id. The alarm reads the agent's transcript mtime from `~/.claude/projects/-home-amipo-workspace-Glass-of-water/*/subagents/agent-ID.jsonl`.
- `runs/q/util.jsonl` gets one line a minute: busy threads, cores held per role (fillers apart), GPU use, memory and power, budget, disk, queue reasons and alarms.
- `runs/sched/` holds my launchers, for example `slot_r4.sh` for the architecture agent's card slot.

## Rules I keep

- Change a shell script that may be running (qrun.sh, slot.sh, pair.sh, d8two.sh) only by writing a new file and `mv` over the old one. Bash reads a script by offset, so an in-place rewrite runs half a line in every qrun still waiting (10:07 on 2026-11-23, after my in-place edit at 08:14). `sed -i` renames and is safe; Python `open(p, 'w')` is not.
- Test every planner change on dummy `sleep` jobs. Use a test daemon: `G2048_Q=<dir> python3 runs/q.py.new daemon`, and give the dir a `roles.json`. Then `mv` the file over the old one and reload.
- Write a new file and `mv` it over a running script. Never edit a running script in place.
- Kill only my own processes, by PID. Pausing a filler with freeze loses nothing. Stopping a filler happens only for fillers added with `--yield`.
- No sudo. Settings that need root go in the section at the end.

## Measurements

2026-11-21, from 24 h of jobs (`q.py history 24`, at 13:24):
- Cores with no job: 0.70 of 8 (9% idle). Minutes with 2 or more idle cores: 15%.
- CPU threads busy: 9.1 of 16 (43% idle). The jobs hold whole cores and use one thread of two. Each d8 game is one thread on a 2-thread core.
- No planner job held the GPU in 19% of the minutes. The gaps were 10:37 for 80 min (both research agents stopped on an expired login), 12:02 for 74 min (a 35 s GPU job waited on the declared budget while 16.7 GB was available) and 06:18 for 24 min.
- Core-hours held: tech 132, net 60, speed 2.
- The GPU reads 27 to 43% use with no compute job. That is gnome-shell at P8 and 7 W. Real compute shows as power above 20 W.

## Changes

- 13:16: I set the d8 fillers' declared memory to their peak + 0.3 GB. The networks GPU job then started after waiting 73 min.
- 13:30:54 reload: added `--filler` (freeze and thaw), the value reservation of the budget, give-back of cores from fillers to jobs that gave cores to a claim, the drop of orphan queued jobs (the qrun waiter's PID and start time are recorded at `add`), the utilisation log, the alarm, and the `util`, `history` and `alarm` commands.
- 13:31: I marked the seven d8 jobs as fillers. Three paused, and the techniques feed run got cores 0 and 1 back.
- 13:32:03 reload: the utilisation log records GPU power.
- 2026-11-23 10:11:57 reload: shared clients on CLIENT_CORES = 1 core (no boost); third-client gate on the mean of up to 10 min of card use (card_util span 600 s, at least 120 s) under CARD_THIRD 85%. The 2-core baseline of 96% was a 1-minute peak; the long mean of two clients is 64 to 66% (architecture agent, 428 samples).
- 2026-11-23 07:10:16 reload: ensure_d8. While runs/q/d8_keep exists, one d8 filler (net_d8_SEED, d8two.sh 8 A B 60 nA nB 1.5, value 51, kind net) is always queued or running; requeue_d4 of a d8 filler queues no d4 job (ensure_d8 replaces it). Remove runs/q/d8_keep to stop. Backup: scratchpad q.py.bak_d8keep.
- 2026-11-23 06:48:01 reload: shared card weights (with the data agent). --gshared KEY:MIB; gkeys, gpu_need, gsrv_start, gsrv_reap, cardmib; runs/q/gsrv.json lists the servers the planner started (only those are stopped). Server unit g2048-gpuw-KEY.service, RAM GSRV_RAM 2 GB, stop after GSRV_IDLE 60 s without a running client. Test env G2048_Q_GSRV (fake server) and G2048_Q_GPUFREE (fake card). Backup: scratchpad q.py.bak_gshared.
- 2026-11-23 02:13:22 reload: the card goes first. In the value reservation, a CPU-only job J keeps nothing from a card job j when mem_left(J) < LOW_MEM already. cpu_make_room: a non-filler CPU job waiting on memory stops d4 fillers (d8_make_room d4_only) unless card_can_start finds a card job that can start now. Backup: scratchpad q.py.bak_cardfirst.
- 2026-11-22 23:01:02 reload: decl_left counts room by decl_room: up DECL_YOUNG (600 s) or more, min(cap, max(1.3 x rpeak, rpeak + 1)) - rmem; younger, cap - rmem. mem_critical: real available under MEM_CRIT (2 GB) stops the newest non-filler heavy job (TERM to every pid of its cgroup, requeue flag, so finish() requeues it and its qrun keeps waiting), then holds 60 s. Backup: scratchpad q.py.bak_measured.
- 2026-11-22 22:59:14 reload: the user lifted the count rule. HEAVY_PER_KIND = 2 heavy jobs on the CPU and 2 on the card. A second heavy job of its kind needs decl_left >= HEAVY_MARGIN (3 GB): MemAvailable less the room of every running non-filler job to its declared cap, less its own declaration (shared network once). Card memory through gpu_plan_free as before. A CPU heavy beside a card heavy keeps the measured-peak formula (mem_left >= 4). The d8 stop rule counts the declared shortfall too. Backup: scratchpad q.py.bak_two.
- 2026-11-22 20:18:36 reload: two alarms. WAIT CYCLE (wait_cycle: queued jobs whose waits name each other in a loop, and no start for CYCLE_AFTER = 300 s). CARD IDLE (card_idle: no running card job for CARD_IDLE_AFTER = 600 s, counted from the last card job end or the queued job's arrival, while a card job is queued; any cause). Both show in `q.py status` and `q.py alarm`.
- 2026-11-22 20:14:44 reload: no wait cycle between the value reservation and GPU first. GPU first skips a GPU job whose wait is "reserved: <this job>", and the reservation skips a job whose wait is "GPU first: <this job>". Seen 19:38 to 20:13: card and 5 cores idle 35 min. 20:16:15 reload: fillers make no floor claim and take no loan (a claim flap every 5 s). The 14:15:22 reload made card_hours an exponential decay, half-life 6 h (CARD_HALF_H).
- 2026-11-22 04:18:18 reload: card fair share. At equal value, queued card jobs sort by their role's card hours in the last 12 h (card_hours, CARD_FAIR_H), least first. Card jobs of research default to value 55; a short job that speeds up every later card job goes above (byte checks at 58).
- 2026-11-22 02:56:00 reload: card boost. A GPU job (1000 MiB or more) that declared under 4 cores takes up to 4 at start, from free cores, then fillers; never while a non-filler waits for cores; extra cores go back (all or nothing) when one waits later. Measured: 2 cores 628 s, 4 cores 540 s, 6 cores 534 s (architecture agent, 500 games from empty).
- 23:24:03 and 23:25:21 reloads: d4 fillers are stopped and requeued instead of frozen (for cores, for low memory, and any found frozen), so their memory returns. Fillers do not start while a job waits for lent cores. Audit scripts: scratchpad sched/idle.py (by hour), cls.py, keys.py, thr.py (by class).
- 21:41:55 reload: the d8 stop rule may also stop other agents' d4 fillers (the coordinator); they come back as my net_d4 fillers. Gate 3 restart net_1121_202731 set to value 56 and started at once.
- 19:38:38 reload: stopped fillers come back as d4 fillers (net_d4_SEED, d8two.sh 4, two series of 1,000 games, traces macroxue/run/mx_d4_qSEED.bin) for the networks agent's block-state training (about 8,000 games wanted). One d8 filler always stays. Victims: my own d4 jobs first, then d8 oldest first; other agents' d4 fillers are never stopped.
- 17:43:21 reload: the coordinator's young-peak rule. While a job's peak is under 10 min old, its growth room is min(cap - current, max(1 GB, 50% of current)), not room to its cap. The 4 GB reserve and the filler freeze under 4 GB stay the real safety. Small research jobs are never paused for GPU jobs (the coordinator, 17:42). Fillers wait 2 min while a GPU job takes the room that d8 stops made, and a stopped filler is never thawed. First live d8 stop: 17:40:23, five jobs, 3.2 GB, net_1121_173453 started 17:40:35.
- 17:39:04 reload: a heavy GPU job blocked on memory stops d8 fillers, oldest first, until it fits (a stop loses only the game in progress). Each stopped job is requeued as a fresh d8two.sh filler with seeds from 61001 (runs/q/d8seed). If stopping every d8 filler would not be enough, none is stopped. The fresh logs go to runs/sched/d8/.
- 17:14:14 reload: one memory formula for every start. MemAvailable less the growth room of running non-filler jobs (cap while the peak is young, peak once stable) less the declared need (shared once) must leave 4 GB. The 28 GB budget is display only.
- 17:00:40 reload: the coordinator's second-heavy formula (MemAvailable less growth room to peak of running non-filler jobs less declared need, held share once, must leave 4 GB). Fillers count at their present memory, in it and in the budget. Card slots are queued with runs/sched/slot.sh.
- 15:41:33 reload: GPU jobs go first at equal value. 15:43:33 reload: one GPU heavy job beside one CPU heavy job, with a memory projection (peaks of the running jobs plus its own need leave 4 GB, shared f94 counted once), and a waiting heavy GPU job holds heavy CPU jobs back.
- 14:09:20 reload: the margin is the smaller of 1 GB and 20% of the peak (the coordinator's decision). Heavy queue values: architecture slot 60, networks GPU jobs 56, data 53 and 52. New d8 jobs run two games per filler core with runs/sched/d8two.sh, and the running d8 jobs keep their pinning.
- 13:52:35 reload: a GPU job held back by the heavy rule no longer keeps budget (GPU first, yield reserve). The `nopause` mark keeps a filler under measurement from being paused for cores.
- 13:36:54 reload: the coordinator's measured budget and its three guards. (1) A job counts at peak + 1 GB once its peak has not grown for 10 min, before that at its declaration, and its cap stays. (2) 4 GB of real memory stay free at every start. Under 4 GB available, one filler is paused per plan and nothing starts, and fillers resume above 6 GB. (3) One job above 4 GB declared at a time. The old filler rule (peak + 0.3 GB after 10 min) is gone.

## Research (standing order of 2026-11-22: search and read scheduling, cgroup and GPU-sharing sources all the time; every source is one line in g2048/RESEARCH.md)

Next reads: memory.pressure (PSI) as a start signal; systemd-oomd; NVIDIA time slicing of contexts on one GPU; multi-process GPU servers (Triton-style batching) against our flight server; HTCondor or Flux for one-node GPU queues.

## Open problems and next steps

1. (Done at 13:36:54, with the coordinator's guards.) The memory budget was the bottleneck. At 13:31, 28 of 28 GB were declared while about 14 GB was in use and 16.4 GB was available. One GPU job and seven small jobs waited on it. Proposal for the coordinator: after 10 minutes, count every job at its measured peak plus a margin (2 GB, or 20%), keep its cap at the declaration, and keep the real-memory check (available >= need + 3 GB). The risk is a job that grows late, for example a trainer's side evaluation. That job dies alone at its cap, but the sum of the caps can exceed the RAM. This changes how the "one job above 4 GB" rule is enforced, so it needs the coordinator's yes.
2. d8 pair result, 14:08: alone 27.7 and 28.5 moves/s, paired on one core 18.2 and 20.1 moves/s. That is 0.68 of the alone speed per game and 1.36 times the games per core: 6.76 games per hour per core alone against 9.24 paired. One pair over 30 min, so it is noisy. The coordinator approved pairs for new d8 jobs only, at 14:09. The tool is runs/sched/d8two.sh.
3. The d8 fillers are never `--yield`. Since 17:39 the planner stops them for heavy GPU jobs (each game is written when it ends) and requeues them with fresh seeds. The d8 games use one thread per core. The pair test is runs/sched/d8pair.py, logged to runs/sched/d8pair.log. Two games per filler job (two `play.sh` in one job, one per thread) would double the games per core held. The SMT slowdown per game is not measured yet.
3. The GPU flight could serve the CPU rollouts of the agents. Each agent has to choose that, so I can only point out the GPU's idle minutes.
4. GPU fillers: a filler that holds GPU memory is stopped for a GPU job only when it was added with `--yield`. Freezing it would keep its GPU memory.

5. (Done 2026-11-22 01:15: slot.sh 9 GB, 11 for frozen-conf scripts.) Once G2048_ENVLAZY=1 is in runs/player.conf, a card player needs about 6 GB shared plus 3 GB private (peak RSS 6.68 GB on the 500-game byte check), 2 GB less than before. Then lower runs/sched/slot.sh from 11 to 9 GB and tell the agents they may declare 9 GB for card players. A further 414 MB may come off with lazy zstd dictionaries.

6. Pending, on hold (networks agent, 04:57: NETDROP in player.conf since 04:55 on luck_v22n; it measures the peak with a 32-game pair first). Architecture agent, 01:16: if G2048_NETDROP=1 goes into runs/player.conf, a card player drops a further 1.1 GB (VmHWM 9.48 to 8.34 GB on memcard.sh). Then lower runs/sched/slot.sh from 9 to 8 GB and tell the agents. Its card check is speed_1122_011514 (dropin1.sh, value 56).

## For the user to apply

Written 2026-11-27 17:35 by the new scheduling agent. None of these is applied. Each line says what was measured.

1. Restart Firefox (no command, just close and reopen it). Measured 17:25: the integrated GPU holds 4.79 GiB of system RAM (`cat /sys/class/drm/card2/device/mem_info_gtt_used`), and Firefox pid 3796977 (running since 11-20) holds 3.29 GiB of it (drm-memory-gtt in /proc/PID/fdinfo). No line of /proc/meminfo shows this memory. Expected: about 3 GB more for jobs. Check after: the same `cat`, and MemAvailable.
2. Try the performance profile for one night: `powerprofilesctl set performance` (back: `powerprofilesctl set balanced`). Measured 17:30: Tctl 100 C, mean 3.2 to 3.8 GHz of 5.1, profile balanced. If the performance profile raises the fan curve or the power limit, every job runs faster. If the temperature stays at 100 C and the frequency does not move, it changes nothing and can go back. The sampler scratchpad sched2/hw.jsonl records temperature and frequency every 30 s, so the two nights can be compared. A cooling pad or lifting the back of the laptop is the same lever.
3. More swap, or compressed swap. Swap is 8 GB and 6.9 GB of it is used by the desktop. Jobs have swap off, so this is only room for the desktop to move out of RAM. A second swap file of 16 GB:
   `sudo fallocate -l 16G /swap2.img && sudo chmod 600 /swap2.img && sudo mkswap /swap2.img && sudo swapon -p -2 /swap2.img`
   (/ has 88 GB free now and a table of 59 GB is being written there until about 20:00, so not before the disk is back above 60 GB free.) Or zram, which costs no disk: `sudo modprobe zram && echo zstd | sudo tee /sys/block/zram0/comp_algorithm && echo 8G | sudo tee /sys/block/zram0/disksize && sudo mkswap /dev/zram0 && sudo swapon -p 100 /dev/zram0`. Not measured yet. I will measure what the desktop's cold pages compress to before asking for it.

## Effects to watch

- (Done at 14:09.) The +1 GB margin gained little on small jobs. A d8 job peaks at 1.5 GB and caps at 2 GB, so it counts at its cap. A margin of 1 GB or 20%, whichever is smaller, would let small jobs count closer to what they use. That needs the coordinator.
- The heavy rule is the user's. Since 15:43 the coordinator allows one GPU heavy job beside one CPU heavy job. It serializes every job above 4 GB. That covers the GPU player, the feed runs and the data jobs of 7 to 9 GB. At 13:37, four heavy jobs waited behind two heavy jobs that had started before the rule.

## NVIDIA MPS (architecture agent, 2026-11-23; the user approved a trial at 10:45, relayed by the coordinator)

CLOSED (2026-11-23, architecture agent): no gain. 3,000 games took 284.3 s time-sliced against 284.8 s under MPS, with the same
bytes. Two shared clients alone keep the card at 70%: they are bound by their own CPU. The daemon is stopped, and no planner
change follows. The commands below stay as a record.

Our user runs the MPS daemon, with no sudo and no change to the card's compute mode (it stays Default). Only a process whose
CUDA_MPS_PIPE_DIRECTORY names this pipe joins MPS. Every other CUDA process (the desktop, jobs without the variable) keeps
its own time-sliced context. The shared f94 server and all of its clients must be on the same side, because CUDA IPC does not
cross between an MPS client and a plain context.

    MP=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/mps
    ln -sfn $MP /tmp/claude-1000/g2048mps; PIPE=/tmp/claude-1000/g2048mps/pipe
    (a Unix socket path holds 108 bytes at most and $MP/pipe/control is 124: through the long path the daemon starts, cannot
    bind, and every client runs time-sliced without a word; the 10:37 trial ran that way)
    start:  CUDA_MPS_PIPE_DIRECTORY=$PIPE CUDA_MPS_LOG_DIRECTORY=$MP/log nvidia-cuda-mps-control -d; [ -S $PIPE/control ]
    stop:   echo quit | CUDA_MPS_PIPE_DIRECTORY=$PIPE nvidia-cuda-mps-control
    a job under MPS: export CUDA_MPS_PIPE_DIRECTORY=$PIPE CUDA_MPS_LOG_DIRECTORY=$MP/log
    check:  nvidia-smi --query-compute-apps=pid,process_name --format=csv shows nvidia-cuda-mps-server, and the clients as M+C in nvidia-smi

Trial: net/mpstrial.sh (planner job speed_1123_103403, --gpu 7400, the whole card). It runs its own f94 server and two
clients of the live player, 300 games each from 28672, in four phases: time-sliced, MPS, time-sliced, MPS. It measures card
use and wall time and checks that the bytes are the same in every phase. If MPS gains, the daemon has to outlive any one job:
run it as a user unit (systemd-run --user --unit=g2048-mps with the start command and -p Type=forking), start the f94 server
with the two variables (gpuw_server.sh start), and give the variables to every --gshared client in gsrv_start.

- 14:19 card_drain (q.py): lower-value shared clients stop at a segment end for a waiting --oldbin card job of higher value that fits the empty card. Segment end = a new luck pid in the job since the drain began, or no luck pid for 30 s. card_hold also counts --oldbin jobs that wait on memory. Backup q.py.bak_drain. First use: the g1h arm net_1123_131347.

- 15:27 decl_room: up 30 min or more = real peak + max(0.5 GB, 10%), capped at the cap (coordinator 15:35). Wait text names the largest room. Backup q.py.bak_declold.
- 15:28 heavy order: CPU heavy jobs in value order (a ready higher-value CPU heavy job waiting on the heavy guard holds lower ones). Backup q.py.bak_heavyorder.
- 15:50 --follow (idea 2): bin/luck_fol md5 5f0c6a2e, from mnt src_sched (private copy of src at 15:10 + --follow + --anti). runs/sched/follow.sh LO GAMES SEED POOL OUT [ARM ARGS]: base once into traces/base/, arm on top. Byte checks 12 and 96 games pass on the CPU; the card path is not checked yet.
- 16:14 --follow card check passed (from empty, 200 games, same bytes, 18x on B at gate 31744, 36x per paired read with the base shared).
- 16:15 re-read queued: split28672 x4 (value 56), own26880/own23552/own16384 x2 (value 55). Pools from 11-20/21 rung-4 games: close, not exact (networks agent).
- 16:25 luck_fol = luck_v23 bytes on live conf (50 games, seed 904). Merge patch runs/sched/follow_anti.patch sent to architecture.
- 18:11 gpu_plan_free: shared clients up 300 s count at peak held (CLIENT_SETTLE). Backup q.py.bak_promise.
- 18:28 --follow merged in shared src (luck.rs 2bbacbcec867). runs/sched/follow.sh and reread.sh default to bin/luck_fol; switch PLAYER_BIN to the next shared build for new reads.
- 23:15 client spike accounting (one spike per key), unboost floor + boost cleared on requeue, util division guard, filler backfill. Backups bak_spike/div/boost/backfill.
- 23:24 clientlow 2.5, learned decl, EASY --est, SMT soak chrt -i, bases.py catalog (follow.sh uses it). Next: test of bases prefix, idea 4 with architecture.
- 23:28 RULE: chmod --reference=X X.new before mv (qrun.sh lost +x 23:23 to 23:25:52).
- 23:35 item 7: glibc arenas (256-thread rayon pool) hold ~1.4 GB per client; MALLOC_ARENA_MAX test speed_1123_233448 queued.
- 00:08 arena test negative (bytes same, anon same). Client spike now on anon+shmem after ASPIKE_SEEN 1200 s (backup bak_anonspike).
- 00:12 luck_fol2 default for follow/reread/bases (same bytes as luck_fol, SAME_BYTES map keeps the key).
- 01:14 drain fix (card_free_for, drain_watch, NEVER FITS); card filler rules; basegen.sh + basegen.list; bases.py --chunk.
- 01:22 RULE: after each q.py edit confirm a 'start' line in daemon.log (01:14:05 to 01:22:19 nothing started: my edit dropped 'if r is None:').
- 01:25 RULE: every q.py change goes through runs/sched/qdeploy.sh CANDIDATE (qdry diff, --accept for intended diffs, auto rollback). Never mv over q.py by hand.

## 2026-11-24 02:18 card fill fixes and the ct6 fit check
- DRAIN_LOW 85% for 600 s (was 30% for 900 s). A hold that keeps the card under the goal for 10 min is dropped.
- glearn: a client joining a running server needs GLEARN_F 1.10 x the largest card memory of GLEARN_N 4 or more settled runs of the same mem_key, capped at its declaration. The ledger records gpu_peak and gkey.
- Card budget: the f94 server holds 5726 of 7776 MiB, so clients share 2050. Flight 256 clients hold 470 (four fit). FLIGHT 1024 slots held up to 584 (three fit).
- ct6 host RAM per client: flight 256 is 1.63 steady and 1.73 peak. FLIGHT 1024 is 2.4 steady and 3.16 peak. Flights 2048 and 4096 are 3.6 steady and 4.0 peak.

## 2026-11-24 03:16 the coordinator's card rules (03:12)
- A hold keeps the card under 85% for at most DRAIN_LOW_S 600 s in all. No restart when clients end. Then no hold for that job for 2 h.
- qrun.sh rule 6c: a measurement that can be answered without a drain runs in fewer clients.
- glearn is keyed by mem_key and gshape (FLIGHT from the conf at start, PLAYER_FLIGHT, G2048_GPUCHUNK). GLEARN_N is 2 and GLEARN_F is 1.10. The learned size may be above the declaration. Unsettled running clients count at it. Jobs without a stored gshape (before 03:13) do not count.
- bases.py: a conf whose full md5 is in no SAME_CONF entry is keyed by its moves-only form (no blank lines, no comment lines, no FLIGHT line), through SAME_CANON. The live form 7bb1eeb4 maps to c0761c277b, so the key stays a81d905e0877.
- Runs I watch: no ct6b any more. Architecture's fl1024chk (value 58) gets the byte check at FLIGHT 1024.

## 2026-11-24 07:28 RAM per card client: measurements and ideas (the coordinator's morning ground)
Measured 07:24, smaps_rollup:
- Re-read client net_1123_161530_3262540 (luck_fol2, own16384, follow at 16384, FLIGHT 1024) has Pss_Anon 4.60 GB. That is a 1.90 GB heap plus 2.59 GB of 64 MB malloc arenas. File pages are 65 MB. Private_Dirty is 4.61 GB.
- A techA client (luck_t3a, the same follow) has 5.28 GB.
- A late-pool client (luck_v23x, entry_28672, flight 256, no follow) has 1.75 GB.
- Frames (--tb, pread), the envelope (--envpol, pread, 7.7 MB index) and the --umask tables (0.4 MB) are not in the anon memory.
Ideas:
1. The follow trace trim: the trace is read whole into Vec<Vec<u64>>, about 766 MB for own16384, but 0.0 moves are replayed at LO 16384. Keep each game only under the largest LO and stream the file (patch sched/mem/follow_trim.patch, sent to architecture 07:27). It saves about 0.77 GB per re-read client and the transient peak of the read.
2. glibc malloc knobs on the same binary (MALLOC_ARENA_MAX, MMAP/TRIM thresholds). They cannot change bytes. The test is sched/mem/memtest.sh.
3. mmap the follow trace (MAP_SHARED, read only) with a game offset index. Clients that follow the same base then share one copy through the page cache, and it is reclaimable, so MemAvailable counts it. This is for arms that do replay (LO 31744).
4. T1/T2 game tables: 566 MB average and 1.63 GB peak at FLIGHT 1024, per process. Possible work: size them per PIPE group, free them between groups, or one process with more games in flight (in-process --arms) sharing one set. This is architecture's.
5. One process for several arms (in-process --arms): the per-process fixed costs (CUDA context, net mapping, libraries, arenas) are paid once. This is architecture's planned work.
6. A shared leaf or transposition cache through /dev/shm across clients of one conf. I expect few cross-client hits (different games), so this is low on the list.
7. Planner side: a paused filler keeps its RAM. net_d8_1079001 has been paused 4 h with 1.1 GB real. It is not mine to stop, so I leave it and note it.
8. For the user (system settings, not applied by me): KSM (/sys/kernel/mm/ksm) would merge identical pages across clients only with madvise(MERGEABLE) in the binary, so it is not useful as is.

## 2026-11-24 08:45 memory guard and open checks
- A new client of a settled group counts max(group steady, client_own). client_own is its command's largest real peak in the ledger or an earlier attempt, else its declaration if above CLIENT_STD 8 GB.
- A settled client's growth room now goes up to its own real peak.
- MEM_CRIT is 3 GB, because Claude Code's reaper acts near 2 GB available.
- OPEN, by hand: the watcher for the own16384 seed 3 base was reaped at 08:41. Check with `python3 runs/sched/bases.py find /mnt/steamlibrary/g2048math/pools/own/own16384.bin 3 5930`, then send the pool notice to tech A (a82f0abb3d452d9f9) and networks (a61f0c6583c69c688).
- OPEN: sched/mem/grow.sh (pid 1874352, nohup) samples client anon memory until about 10:22, written to sched/mem/grow.log. Its summary watcher was reaped, so read the log by hand.

## 2026-11-24 08:46 idea: time-share memory by phase (the coordinator), and process recycling (mine)
- The coordinator's idea: stagger client starts so the memory peaks do not coincide, the way a scheduler interleaves jobs with complementary resource curves.
- The measured shape: a client's anon grows with process age, not with game phase (sched/mem/A_base.trace: 1.76 GB at 31 s, 2.60 at 342 s; live clients 4.4 to 4.6 GB after 1 to 2 h). So the curve to interleave is the age curve. With N clients at ages spread evenly over a run of length L, the sum is N times the mean of the curve over [0, L], not N times its end value.
- My combination: recycle the process. Run each long follow arm as chunks of K games with --first (the absolute game number is kept, and basegen's chunk check proved two chunks equal one run, out and trace). Each chunk is a fresh process, so its peak stays at the early level. The cost is one start per chunk: the net checks in 2 s and the trace load is gone with luck_trim. The planner then also gets a natural gap per chunk, and can stagger the chunk starts of different clients.
- Planner part: a stagger rule. Do not start two clients of the same key within S seconds when RAM is the limit, so their young peaks do not stack. S comes from the growth curve.
- To measure: the growth curve from sched/mem/grow.log (sampler until about 10:22). Then reread.sh with a chunk size against the unchunked run: same bytes, peak anon per process, and games/h.
- 08:52 correction (architecture's mallinfo2 measure, N/luck_mall, 2,000 games): the growth is not process age. It is the T1/T2 game tables of the games in flight: 0.4 MB a game early, about 2 MB a game late. Heap in use 1.58 GB at 30 s, 1.69 at 300 s, 2.88 at 360 s, 3.21 to 3.26 at 600 to 720 s, with T1/T2 0.40, 0.48, 1.65, 2.00 GB. Not a leak, little fragmentation (0.17 to 0.50 GB free inside the heap). The flat 1.1 GB beside T1/T2 looks like per-thread search contexts (64 MB class 1 leaf table a thread).
- So RCHUNK does not cap memory by itself: a chunk's games reach the late stage like any others. It only helps with K under the flight (fewer games in flight) or with the trace window skip (luck_trim2, coming).
- What it means for the fifth client: the tables scale with the total games in flight on the machine, not with the client count. Five clients at a flight of about 820 hold the same tables as four at 1024. The fifth client costs only its fixed part (about 1.1 GB contexts plus the heap base). The card question is whether a smaller flight per client keeps the GPU batches full.
- Phase time-sharing still holds in one form: all games of a fresh client are early together, so a fresh client is small for about 5 min. In steady state the stage mix is constant, so the stagger only matters at starts.
- Next lever: G2048_TSHRINK=1 (architecture, on against off, 1,000 games, two rounds, peak T1/T2 and wall). Same bytes by construction.
- 09:16 q.py deployed (backup q.py.1124_091522), the coordinator's 09:13 order. Card clients are counted to their expected long-run size, CEIL_BASE 3.0 + flight x 2 MB (F1024 5.0 GB, F128 3.25 GB), raised to the anon peak of any same-flight client older than 1 h (the live one: 5.05). Room = that size less the present size, for young clients too. The key's spike is SPIKE_MIN 0.5 GB, or the anon peak above that size once watched. Measured on the live state at 09:13: the old guard counted the two settled clients at 3.4 GB of room (1.3 GB of it twice: room to rpeak plus spike rpeak - steady, and mostly file pages) and the young third client at 1.0 GB (it grows from 1.45 to about 5). The new guard counts 1.5 and 3.55. Same total today, but the room sits where the growth will come. A fourth F1024 client does not fit: about 6 GB stays once the three have grown, and a fourth needs 5 plus the 2.5 floor. The levers for a fourth: TSHRINK (architecture, testing) or a smaller flight in that client's conf.
- 09:52 card fillers keep their cores (q.py.1124_095036 backup): card_filler(x) is not a victim of pause_fillers unless a card job asks (card=True at the card-cores and client-cores calls), and resume_fillers(card_only=True) runs before the start loop, so a paused card filler takes a freed core before the queue.
- 09:52 TSHRINK (architecture round 1, 1,000 games): wall 944 s against 1,127 s, peak T1/T2 767 MB against 2,234 MB, RssAnon at the end 2.20 GB against 3.94 GB, same bytes. Fixed part 1.2 GB, not per-thread contexts (luck_mall2 counts none), source not found yet. When round 2 agrees and the conf line lands: CEIL_BASE/CEIL_PER to about 2.5 GB at F1024, checked on the live clients, then a fourth and fifth client.
- 10:31 growth curve (sched/mem/grow.log, 08:45 to 10:22): clients plateau in 10 to 15 min (F1024 no TSHRINK 3.8 to 4.0 GB, TSHRINK 2.0 to 2.2, F128 3.7 to 3.8, F512 basegen chunks 1.9). The outlier is techA/surv/asp.sh (luck_t3p): 4.9 to 11.1 GB in 9 min, twice; sent to architecture for a heap profile. Lesson: a waiter that polls with pgrep -f PATTERN matches its own shell's command line and never ends (bfjbvldds); use a pid file or pgrep -x.
- 10:46 card model (architecture, SM busy sampled every 2 s, 10:28 to 10:45): one FLIGHT 1024 PIPE 6 client is about 20% of the card (2 clients 40 to 44%, 3 clients 64%). Card time saturates near 5 clients, card memory caps at 4 (weights 5,765 MiB + 4 x 470 on 8,188). So the 85% goal needs 4 clients at all times. Each client takes 1 core (2 threads) of the 8. CUDA graphs: same bytes, flat wall, dead.

## 2026-11-24 22:05 state at the stop (scheduling agent)
- Live q.py is candidate 58 (backup of 57: runs/q/qpy_backups/q.py.1124_220144). New one-job set options: `--emguard 1` (memory test without the growth room of running --fullroom jobs, no late gate, emergency_stop stops and requeues it and memhold keeps it out until the --fullroom job ends) and `--oncpu LIST` (a --low job on named threads, never on --fullroom or --noguests cores, RAYON/OMP at its core count).
- lossfind tech_1124_215640 runs since 22:03:00 with --emguard 1 --oncpu 8,9,10,11 at nice 19 beside tech_1123's record workers. It gets a full thread only while tech A keeps one record worker stopped.
- basegen runs luck_v26 (basegen.sh default since 21:08). The v26 trace check passed on 16 games (scratchpad v26chk/). The basegen card filler is held by the 22:00 step-aside until the union ends.
- Open: the union's after table (sched/union_rate.py 20) past 23:00; at the union end (about 01:22) scale 1 math_1124_183046 on 4 cores (RAYON 7) with data_1124_192808 on 2; sched/union_mem2.sh samples to 01:00.

## 2026-11-25 18:17 card guest rule (scheduling agent, the coordinator's order)
- q.py candidate 60 (backup of 59: runs/q/qpy_backups/q.py.1125_181633). CARD_GUEST_AFTER = 120 s. After that much card idle time with a card job queued, a card client that finds no shared core and no idle thread runs as a guest (idle_cpus) on one thread of the running job of least use. guest_host() skips --fullroom, benchmark, fast-lane, paused, stopping and adopted jobs, and uses --timed jobs only when nothing else can host. The log line starts "card guest:".

## 2026-11-25 20:18 yields only when they buy a start (scheduling agent, the coordinator's order)
- q.py candidate 61 (backup of 60: runs/q/qpy_backups/q.py.1125_201756). yield_helps(j, jobs) gates evict_fillers, heavy_make_room, make_room and d8_make_room: the waiter must also have its cores (free, held by running fillers, or claimable by claim_plan under the plan loop's claim conditions) or, for a --low job, its threads. claim() is now claim_plan (pure counting) plus claim_apply. Seen 20:12:21: the basegen client yielded to math_1125_185515 (4 cores, 1 or 2 free) and the card idled. Test: scratchpad sched/test_yield.py.

## 2026-11-25 22:15 straggler release, log only (scheduling agent, ideas round BEST)
- q.py candidate 62 (backup of 61: runs/q/qpy_backups/q.py.1125_221340). wk_sample: busy worker processes (half a thread or more) every 30 s; wk_max = the largest count held 5 min, wk_cores its cores then. straggle_tick: with jobs waiting for cores, a job that ran fewer than wk_max workers for 10 min logs "straggler (log only)" and the cores it would give back, ceil(wk_cores * workers now / wk_max). STRAGGLE_ACT = False: flip after a night of log lines. `q.py set NAME --shrink N` keeps a running job's first N cores now (sets its cores to N so regrow does not undo it).

## 2026-11-25 22:45 runs/pairtest.sh, a paired test that plays only the arm (scheduling agent, coordinator pick 5)
- `bash runs/pairtest.sh ARM.conf GAMES SEED [POOL|-] [--looks 4] [--chunk 250] [--env K=V] [--name N] [--make-control]`. Outside a planner job it submits itself through runs/qrun.sh as a card client (f94 shared, --ram 6 --gpu 600 --value 60 --kind speed by default) and waits.
- The control is the live conf's cached base (bases.py find POOL SEED GAMES --out-only, in a clean env), so only the arm plays. The reads are runs/pairtest.py: band weights fitted once on the control's GAMES games, fixed for both arms (unbiased at every look); one-sided O'Brien-Fleming bound c_K / sqrt(n / N) for a clear gain stops early, and flat or negative reads always run to N.
- Results in /mnt/steamlibrary/g2048math/pairtest/NAME (looks.txt, result.txt, treat.out, t_cF.out chunks; a stopped job resumes at its first missing chunk).
- Cached controls: `python3 runs/sched/bases.py list` (key a81d905e0877: empty seeds 1, 2, 3 at 4000 games, 30010 to 30025 at 500, 20261125 at 2000 out-only, adopted 22:40 from architecture's id_u arm).
- bases.py: adopt OUT - POOL SEED [--started EPOCH] registers an out-only base; find ... --out-only finds those too.

## Heavy head first (cand63 02:17, cand64 02:20, 2026-11-26)

- The 02:05:52 gap: the gate was the EASY memory backfill (heavy_backfill_ok), not the shares-f94 path. data_1126_013253 lacked about 2 GB. mem_shadow left out jobs without an estimate, so the head's shadow fell on the card client's end at 03:18 and net_1125_222954 (3000 s) "ended before" it. Card cores back (unboost) only gave it its second core. The replay test (scratchpad sched/test_heavy0205.py) reproduces the start on cand62 at 16 to 17 GB available, with the same "card cores back" line.
- mem_shadow: a running job without an estimate now ends after as long again as it has run (at least SHADOW_MIN 60 s from now). heavy_lack(H, jobs) is the lack it uses.
- heavy_backfill_ok with an unknown shadow: at most BACKFILL_CAP s and one backfill at a time (the job is tagged hbf = head name). A heavy backfill start logs "heavy backfill: X passes H".
- Core reservation: a heavy CPU head that waits on memory and lacks at most RESERVE_LACK 2 GB, or whose memory shadow is at most RESERVE_AHEAD 1800 s away (heavy_reserve), takes the cores-first place. backfill_ok then lets a job pass only beyond the head's cores or when it ends before the later of the head's core and memory shadows. Low and --oncpu jobs pass.
- gather_cores: a waiting job takes cores from fillers and card boosts together when neither alone is enough.
- Card step-off (cand64): a job of CARD_STEP_CORES 4 or more that has waited AGE s moves card clients off their cores onto one thread (idle second thread, spare or guest thread, else the least used job's) when that lets it start now. A guest does not move back onto a free core while the cores-first job still lacks cores (RESERVED, core_reserved). Without it a 7-core job beside two card clients on cores never started.
- Backups: q.py.1126_021710 (cand62), q.py.1126_022050 (cand63).

## set --gpu (cand65, 2026-11-26 07:14)

- `q.py set NAME --gpu MIB` sets the card MiB of a queued or running job. On a running job it also cuts gpu_real (the most it was seen to hold) to MIB, because a settled client is promised at gpu_real. gpu_check raises gpu_real again if the job holds more. MIB 0 is refused for a card job. Backup q.py.1126_071411 (cand64).
- 07:15: tech_1126_062450 (held 1308 at FLIGHT 512, 682 now) and tech_1126_062457 lowered from 1100 to 900.

## GPU first skips fillers (cand66, 2026-11-26 20:59)

- The 20:53 to 20:57 cycle: data_1126_205349 (value 70, CPU) waited "GPU first" on the filler speed_1126_204956_267020 (value 20). The filler had yielded to speed_1126_204956_266994 (64), but its wait read "card cap", so the yield-hold skip missed it. 266994 waited "reserved" behind the data job. Nothing could start.
- The GPU-first rule (memory) now skips a queued card job that is a filler, yields, has a yield hold, or waits "card held:" (card_hold keeps it for a higher card job, which is counted itself). The thread GPU-first rule of --low jobs is unchanged: it keeps one idle thread for a card filler and cannot cycle.
- Replay: scratchpad sched/test_gpufirst2056.py (T0=20:54:30, AV 12.5). cand65 shows the cycle, cand66 starts the data job. Backup q.py.1126_205951 (cand65).

## regrow and guest clients (cand67, 2026-11-26 21:29)

- regrow gives a free core to a running job that holds fewer cores than it declared. A guest card client (idle_cpus, no core) is such a job. It moved to the core but kept idle_cpus (21:26:08, speed_1126_212149 logged "claim ends ... has cores [6] back"), so the status showed it on its old thread and its core's threads counted as guest threads. regrow now drops idle_cpus and logs "share: X moves from a guest thread to core N". Backup q.py.1126_212902 (cand66).
- The two clients that already carry a stale idle_cpus (speed_1126_204956_266994, speed_1126_212149) lose it at their next move or at their end.
- The watcher scratchpad/sched/cardwatch.py now skips fillers and jobs that yield in its 10-minute rule.

## Pause and resume procedure (scheduling agent, 2026-11-27, after the 21:33 to 00:52 pause)

1. Pause: stop my watchers by PID (scratchpad sched/audit/outwatch.pid). Stop the daemon by its PID (runs/q/daemon.lock), then freeze each running job scope with `systemctl --user freeze UNIT.scope`. Write the list to runs/q/pause_DATE/scopes.txt.
2. Leave planner-paused fillers out of that list. A filler the planner paused shows `[filler, PAUSED ...]` in `q.py status` and has `paused` set in jobs.json. Its scope is already frozen, and the daemon thaws it itself on cores it gives it. On 2026-11-27 net_d8_1301001 was in the list, so the hand thaw let it run on its old core 7 from 00:52:20 until the daemon resumed it on core 4 at 00:53:55.
3. Resume: thaw only the scopes in the list, then `python3 runs/q.py start`.
4. A card client frozen inside its alloc wait (G2048_ALLOCWAIT, wall clock) fails at once at the thaw (speed_1126_212229, "CUDA error 2 in alloc"). pairretry resumes such a chunk.
5. Card arms of the stack5 type: submit the next one with `--env G2048_ALLOCWAIT=1800`. A flight can ask for a 1 GiB card buffer (buffers grow to the next power of two), so a client waits for a base chunk to end instead of failing (coordinator decision of 2026-11-27).

## Exit status files (cand68, 2026-11-27 01:05)

- Each job's bash writes its exit status to runs/q/codes/ID (`CMD >> out 2>> err; c=$?; echo $c > file; ...; exit $c`, in place of `exec CMD`). A signal death is re-raised, so a daemon that is the parent still sees -N. The daemon reads the file when it is not the parent (a restart) or when wait4 finds the child already reaped, and clears it at the end.
- No file: "exit code unknown", state failed, code None, runs/q/done gets 125 (UNKNOWN_CODE). Adopted jobs keep the old rule (done when the process ends).
- Found on the way: under cand67 a job that ended fast was recorded "exit 0" whatever its code. The daemon drops each job's Popen object, and subprocess's cleanup of dropped Popen objects reaps the child at the next subprocess call. Then wait4 raised ChildProcessError, and that was read as 0.
- Test: scratchpad/sched/t68/drive.py (a test state directory, six dummy jobs, the test daemon killed and restarted while jobs run). cand68 gives qrun 7, 241 (-15), 0, 5, 125, 124. cand67 gives 0, 0, 0, 0, 0, 124.
- Deployed by qdeploy reload (same daemon pid 1167913). Backup q.py.1126_212902 is cand66, and q.py.1127_010521 is cand67.

## Ledger rows that are not whole runs (cand69, 2026-11-27 01:22)

- `ended_unread(row)`: note "stopped for ..." (a planner stop) or code None with "(no status file ...)". The backfill runtime table and the learned memory table skip these rows. Backup of cand68: q.py.1127_012159.
- Rows of before cand68 for jobs that ran across a daemon restart read code 0 with no note. The filter cannot see them.
- The exit-code audit of 01:20 is in scratchpad sched/audit/ (calls.pkl, match.pkl, crash_link.txt). No journal result rests on a failed job.

## pairtest alloc wait (2026-11-27 03:27)

- runs/pairtest.sh exports `G2048_ALLOCWAIT=${G2048_ALLOCWAIT:-900}` (line 22). A card alloc waits up to 15 min for room. Backup runs/sched/pairtest.sh.bak_1127_0327.

## Card shape by binary, no lowering (cand70, 2026-11-27 16:36)

- Fault seen live at 16:28: the learned client size was keyed by flight shape only. Two luck_v43b runs of the morning held 1,950 MiB (its hash cliff), so every young client of that shape counted at 2,146 MiB for 5 minutes and the second client waited ("1468 promised"). Architecture's set two1 ran one client at a time.
- The stored shape of an L984 conf was `F|P|C|Q|L` and the observed one `F|P|C|L|Q`. So a queued job never matched a sample since 11-24 18:45, and the learned size never acted on a queued L984 client (neither up nor down).
- cand70: `shape_norm` spells every shape in the order F P C Q L B. B is the binary: `gbin` from the cmdline of the process that holds the card (gflight_seen), or PLAYER_BIN in the job's env, or the BIN= line of its conf for a queued job. A sample without `gbin` is `B-` and matches nothing. A queued job with no visible binary is `B?` and learns nothing.
- A settled client counts at max(its own peak, the learned size of its shape and binary). Before, it counted at its own peak so far.
- gpu_need = max(declaration - 200, learned - 300). The learned size raises a queued client's need and never lowers it under its declaration + 100.
- Card numbers: 7,763 MiB usable, the f94 server holds 5,726, clients share 2,037. luck_v43d clients hold 534 to 732 MiB and are bounded at about 930. With --gpu 930: two clients, never three.
- Test: scratchpad sched/t70/test_card.py Q.PY (cand69 reproduces the -109 MiB of planned free). Backup of cand69: q.py.1127_163615.

## Evening model (scratchpad sched/t70/evsim.py, 2026-11-27)

- `evsim.Sim(q.py, 'HH:MM')` runs the planner's own daemon loop on a model machine: time, MemAvailable, the card, cgroups, systemd and starts are faked, one plan every 5 s of model time. `evening.py Q.PY A|B|C END [nocard]` is the order after Lean's u8x solve. Run it through qrun (it takes one thread for 1 to 2 minutes). My first four runs went outside the planner, which the new watcher caught.
- Machine numbers of 2026-11-27 16:30: MemTotal 30.5 GiB, about 19.9 GB available with no job. 5.4 GiB sits outside every counter of /proc/meminfo (GPU driver pages), and 6.8 of 8 GB of swap is used.
- Findings: (1) the 12 GB sq8y re-solve needs 18.2 GB available (12 + 4 reserve + rooms), so it cannot start beside any card client, and it starves while card jobs keep coming. Declared 10 GB with `q.py set NAME --lowmem 1.5` it starts beside two clients and 5.1 GB stays available at its 9 GB anon peak. (2) If the card is empty at the pair's end, sq8y starts at once and holds the 7 GB maskbuild for 74 minutes. (3) The two pair arms take all 8 cores. Card clients step off to one guest thread each after 2 minutes.

## Watcher of CPU outside the planner (2026-11-27 16:24)

- scratchpad sched/audit/outwatch.py runs detached (pid in outwatch.pid, log outwatch.log). The agents' shells, Claude Code and the daemon share one cgroup scope, and every planner job has its own. The scope's CPU less Claude Code's and the daemon's is the CPU of commands run without qrun. One line per 15 s window with 4 s of CPU or more, with the commands. Stop it by its PID at a user pause.
- scratchpad sched/audit/outside.py lists the Bash calls of the day that ran a program without qrun (from the transcripts, wall time only).
- Model run with two long 2-core data closures already running at 20:00: the pair runs one arm after the other (arm 1 waits 52 minutes) and the store is built 50 minutes later. A queued card client that waits for cores also holds a CPU job back through the GPU-first memory rule, whatever the values (seen in the model: arm 1, value 59, behind a value 55 client). Not changed.
- With sq8y (10 GB, floor 1.5) beside two card clients and one more job of 1 to 2 GB, the model reaches 3.6 GB available: the 4 GB guard stops every start. So sq8y beside the headline is only safe with nothing else above about 1 GB running.

## Disk watch of 2026-11-27 evening

- 16:54: / at 69 GB free, falling 15 GB an hour. Lean's u8x table (scratchpad sq/u8x) is 2.7 times uni8q's size for the same files. Projection: 61 GB in all, / near 24 GB at 20:00, the planner's 30 GB stop near 19:35. Reported to the coordinator. Recheck: walk both trees and compare the files present in both (the snippet is in the transcript at 16:54).

## GPU first respects values (cand71, 2026-11-27 17:07)

- In why_not's GPU-first memory block: `if eff_value(g) < eff_value(j): continue`. A queued card client of lower value no longer holds back a higher-value CPU job. At equal value the card job still goes first. Backup of cand70: q.py.1127_170740.
- Side effect to know: the CPU job starts first, and the card client may still start after it under its own lower floor (CLIENT_LOW 2.5 GB), so memory can run tighter than before.
- Test: scratchpad sched/t70/test_gpufirst_value.py Q.PY (through `runs/qrun.sh sched 1 1 --short`).
- The qdry diff can be noise while a job's memory swings (0.6 GB between the two plans). Repeat the dry run before reading the diff.

## The order after 20:00 on the model (scratchpad sched/t70/evening2.py, 2026-11-27 17:05)

- Options: price58, cdfirst, armfloor, oneclient, carry_seq, noarch. One run takes about 25 s at 10 s steps, so it fits the fast lane.
- As armed on cand71: arm 1 waits 45 minutes (first cores, taken by the value 63 pricing, then memory: its 5 GB and the 4 GB reserve do not fit beside arm 0, two card clients and their growth room). Carry solves wait 50 and 105 minutes behind data's three closures (6 cores at 62). Store 1 comes at 01:45 because u8xstore3.sh waits for all three closures (E is 14,000 s). Last job 02:45.
- With pricing under 59, a 2 GB start floor on arm 1 and store 1 after C and D: pair read 21:04, store 1 23:09, last job 01:50.

## Disk watch (2026-11-27 17:10)

- scratchpad sched/audit/diskwatch.py, detached, pid in diskwatch.pid, log diskwatch.log, one line every 10 minutes until lean_sq/U.2.done. It journals only if the projected trough of / is under 38 GB. `python3 diskwatch.py once` prints one sample. Sizes in 1e9 bytes, like the planner.
- 17:09: / 91.9 GB free, u8x 19.8 GB against uni8q's 7.8 for the same files (ratio 2.53, falling), trough about 55 GB.
- At a user pause: stop outwatch.py and diskwatch.py by their PIDs.

## New scheduling agent, 2026-11-27 (agent a69e9c2c8f3299ae1): state and tools

- My files are in scratchpad sched2/. The predecessor's are in scratchpad sched/ (t70/ model and tests, audit/ watchers).
- Samplers, detached, reads only, stop them by PID at a user pause: sched2/hwlog.py (hw.jsonl every 30 s: Tctl, mean MHz, busy threads, profile, graphics memory of the integrated GPU with the three largest processes, MemAvailable, memory outside the counters, free swap; pid in hwlog.pid) and sched2/joblog.py (jobs.jsonl every 10 s: per planner scope memory.current, anon, file, shmem, CPU seconds, pressure; machine MemAvailable and PSI; pid in joblog.pid). io.stat reads 0 for jobs that write (the io controller is not delegated), so writes are not in it.
- sched2/evsim.py is the predecessor's model with one fix: a job the planner stops ends in the model (before, its pid was registered again at every plan and it never ended, so a requeue was never exercised).
- sched2/night.py Q.PY U8X_END [opts] is tonight's order on the model (NIGHT_BASE = GB available with no job, NIGHT_ARM = seconds of a pair arm; opts carryfloor, storefloor). sched2/whywait.py Q.PY U8X_END NAME... prints the wait texts of jobs in that model with their minutes.
- Run every model through `bash runs/qrun.sh sched 1 1 --short -- python3 ...` (25 to 30 s each).

## Measurements of 2026-11-27 (how each was measured is in the JOURNAL lines of 17:33 to 18:05)

- Memory outside /proc/meminfo is the integrated GPU's graphics memory (amdgpu GTT): /sys/class/drm/card2/device/mem_info_gtt_used, per process drm-memory-gtt in /proc/PID/fdinfo. The card's f94 server costs no host RAM (five stops and starts, no step).
- Level with no job: 21.3 GB after the Firefox close of 17:53 (19.1 before). Formula: MemAvailable plus the anon and shmem of every planner scope.
- The memory guard: a job waited on a memory rule in 87% of 8,223 minutes with 14.5 GB available (median). Under 4 GB available: 7 minutes in the week. The planner's growth room has correlation -0.03 with the real fall of available memory in the next 30 minutes (confounded by new starts, so it needs the per-job traces of joblog.py to settle).
- Declarations: real peak over declared memory, 645 finished jobs since 11-22: median 0.27 (2 GB or less), 0.43 (2 to 4), 0.54 (4 to 8), 0.79 (above 8). 90th centile 0.60, 0.80, 0.84, 0.94. Card clients 0.39 and 0.65.
- Threads idle inside jobs (ledger since 11-22): 673 of 2,064 thread-hours held (33%). One-core jobs that use one thread: 190 of 270 idle. Card clients: 189 of 311 idle. Next planner line: pack two one-thread jobs on one core.
- Heat: Tctl 100 C at all times under load, 3.2 to 3.8 GHz of 5.1, profile balanced (Lenovo 82Y5: low-power, balanced, performance, max-power).

## cand72 (2026-11-27 17:58): class size, plan floor 3, relax brake, value order on cores

- `class_q(ram)`: 90th centile of min(rpeak, peak) / ram over the last 300 ledger rows of the size class (2 GB or less, 2 to 4 GB), CPU jobs with exit 0 and 60 s or more, at least CLASS_N 30 rows, between 0.5 and 1. `learned()` returns ram x class_q for a job with no learned command size when `relax_ok(job)`.
- `relax_ok`: ram <= HEAVY, no shared or card memory, not a filler, fullroom, short, benchmark or low job, no per-job --lowmem, outside the strict test and the hold. `low_for` returns PLAN_LOW (3) for such a job.
- `strict_fails(j, jobs)` is the test of before (declaration, 4 GB). A start that it would have refused logs "relaxed start NAME ..." and sets `relaxed`.
- `relax_brake`: under RELAX_STOP 3.5 GB available, TERM to the newest relaxed job with the requeue flag, `crit_t` set (so mem_critical waits 60 s), no relaxed start for RELAX_HOLD 600 s. Log line "relax brake: ...".
- Value order: `vfirst` is the first job of the plan whose wait is "cores". A later job of strictly lower value that could start gets the wait "value order: NAME (value V) waits for cores and goes before this job" unless backfill_ok. Card jobs, fillers, fast-lane, benchmark and low jobs are exempt, as under the AGE rule.
- Off switches: G2048_Q_CLASS=0 in the daemon's environment turns (1) and (2) off. G2048_Q_PLANLOW sets the floor.
- Tests: sched2/cand72/test72.py Q.PY (outputs test72_live.txt and test72_cand72.txt). Patch: sched2/cand72/patch72.py IN OUT.
- To read tomorrow: `grep -c "relaxed start" runs/q/daemon.log`, `grep "relax brake" runs/q/daemon.log`, the util log's minutes with a memory wait beside a free core, the lowest available memory.

## cand73 (2026-11-27 18:09): claims, loans and regrow respect values

- Fault: 18:04:02 a networks job (value 59) took cores 3 and 4 of the u8x solve (value 59) by a floor claim (FLOOR net=6 from 11-19). regrow gave cores back only with no job waiting for cores, so the solve would have stayed on 2 cores.
- FLOOR default is net=1,tech=1,speed=1. claim_plan: victims of strictly lower value (a card claimer: lower or equal). lend: lenders of strictly lower value, or up to LOAN_SPAN 20 of value above the borrower when the borrower's predicted time is LOAN_SHORT 300 s or less.
- `regrow(jobs, first=True)` runs before the start loop: a CPU job that holds fewer cores than declared takes free cores before queued jobs, unless a queued job of higher value waits for cores. Card clients and guests are left to the old regrow after the loop.
- Test: sched2/cand73/test73.py Q.PY. Backup of cand72: q.py.1127_180911.

## cand74 (2026-11-27 18:18): pooled rooms, fast lane on real memory, brake by value

- room_total with fn growth_room: the largest single room (or key spike) in full plus POOL 0.5 of the rest (env G2048_Q_POOL, 1 turns it off). decl_room sums stay plain. The strict test (strict_fails) uses the plain sum.
- Fast lane: a job of SHORT_REAL_MAX 2 GB or less starts when MemAvailable less its declaration is SHORT_REAL 5 GB or more.
- Every start that strict_fails would refuse (not fillers, fast lane or benchmark) is tagged relaxed. relax_brake stops the relaxed job of lowest value first (then the newest).
- Backup of cand73: q.py.1127_181810.
- Known gap: a job above 4 GB still meets the declared-sum guard (heavy_block, decl_left under HEAVY_MARGIN). Per job: `q.py set NAME --lowmem -1` passes it. Next: pool that sum too, after the per-job traces are read.
- Known gap: mem_critical (under 3 GB) still stops the newest heavy job, not the lowest value.

## Watchers of tonight (stop by PID at a user pause; each ends by itself)

- sched2/c14floor.py: sets `--lowmem 1` on the c14 solve when it is queued.
- sched2/pairvalue.py: sets value 66 on the pair's arms and reads when u8x_e.sh queues them (until lean_sq/U.5.done).
- sched2/hwlog.py and sched2/joblog.py: samplers, no end.

## Open lines (next pulse)

1. Score tonight: forecast lines of 18:01 and 18:26 in the JOURNAL against runs/q/daemon.log. Count "relaxed start", "relax brake", minutes under 4 GB, and the minutes with a memory wait beside a free core (prediction: under 10% against 36% today).
2. Peak oracle on sched2/jobs.jsonl (Bashir et al.): for every minute the largest future total of the jobs then running, against the present pooled rule, RC-like (sum of each job's 95th centile), N-sigma (mean plus 2 or 3 sd of the total over a window). Violation rate and GB given back. Put the best in the planner.
3. Thread packing: two one-thread jobs or two card clients on the two threads of one core when a job waits for cores (33% of held threads idle inside jobs; a guest must not flap back to a free core while jobs wait).
4. Heat: hw.jsonl has Tctl, MHz, busy threads every 30 s. Relate them, and compare nights if the user tries the performance profile.
5. Memory.reclaim on paused jobs once the user adds swap.

## cand75, cand76, cand77 (2026-11-27 18:31 to 18:40): value order against card clients and floors, brake by value

- share_tick: a guest card client takes no free core while a queued job of higher value waits for cores (wait text "cores" or "value order").
- Start loop: `jump` = a job of higher value already waits for cores in this plan (vfirst). Then no floor claim for a CPU job. A loan only when the borrower can start after it: every blocker (the AGE head `first`, a `vfirst` of higher value) must pass backfill_ok for it. A loan that could not start was pinned and unpinned every 5 s.
- card_step_off for a job of fewer than CARD_STEP_CORES 4 cores (`small`): victims are clients of strictly lower value that hold cores, lowest value first. At least one client keeps its core, and the victims run on that core's threads (second thread first). The 4-core path is as before (any client, guest_thread). cand76: the small step-off runs only when the job passes the same blocker test as a loan.
- relax_brake (cand77): needs one running relaxed job, then stops the running job of lowest value with 0.5 GB or more (not fillers, fullroom, fast lane, benchmark), newest first among equals.
- Tests: sched2/cand75/test75.py Q.PY, with test72 and test73. Backups: q.py.1127_183128 (cand74), q.py.1127_183549 (cand75), q.py.1127_183955 (cand76).
- Seen and not changed: clients on shared threads lower the card's use, and the 85% rule then admits one more client (2.2 GB of RAM each). The card rule looks at card time only.
- Seen and not changed: mem_critical (under 3 GB) stops the newest heavy job. The brake at 3.5 GB comes first now.
- Zero-loss preemption that exists: `q.py set NAME --filler 1` on a running job. The planner freezes it while another job waits for cores and resumes it by itself. Only for jobs that do not count wall-clock time. Ask the owner first (networks did it itself at 18:39).
- How values stand tonight: u8x solve 65, the pair 66 (sched2/pairvalue.py sets it), mathematics' window jobs 64, closures 62, c14 solve 60, closure E 57.
