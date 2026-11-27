#!/bin/bash
# runs/sched/reread.sh POOL SEED ARMS... (scheduling agent, 2026-11-23, the coordinator's and the networks agent's order of 16:30):
# re-read live elements adopted on foreign pools, on our own pools, with --follow against the live player (runs/player.conf).
# One slot = one pool and one seed: the base (live, with its trace) once, then every arm on top of it.
# ARM = NAME:LO:SPEC, SPEC = drop list for PLAYER_DROP joined by '+' (sq8y, uni8q, env, tbx, rel_st11j, ...).
# Each arm is first checked: its first CHK games played in full must equal the first CHK lines of its --follow run.
# Output: traces/reread/POOLNAME_SEED/{base,ARM}.out; read with luckfit.py base.out --pair ARM.out over the seeds.
P=$1; S=$2; shift 2; CHK=${CHK:-16}
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_BIN=${PLAYER_BIN:-/mnt/steamlibrary/g2048math/bin/luck_trim2}; unset PLAYER_DROP
PN=$(basename $P .bin); D=/mnt/steamlibrary/g2048math/traces/reread/${PN}_$S; mkdir -p $D
G=$(( $(stat -c %s $P) / 8 )); G=${GAMES:-$G}
exec 9> $D/.lock; flock -n 9 || { echo "reread: another slot holds $D"; exit 0; }
if ! [ -s $D/base.out ]; then t0=$(date +%s)
  bash runs/player.sh $G $S $D/base.part.out $P --trace $D/base.tr --tracex > /dev/null 2>&1 && [ $(wc -l < $D/base.part.out) -eq $G ] || { echo "reread: base failed ($D/base.part.log)"; exit 3; }
  mv $D/base.part.out $D/base.out; mv $D/base.part.log $D/base.log; echo "$PN $S base: $G games in $(( $(date +%s) - t0 )) s ($(date +%H:%M))"; fi
for arm in "$@"; do IFS=: read -r name lo spec <<< "$arm"; [ -s $D/$name.out ] && continue
  drop=${spec//+/ }
  PLAYER_DROP="$drop" bash runs/player.sh $CHK $S $D/$name.chk.out $P > /dev/null 2>&1
  PLAYER_DROP="$drop" bash runs/player.sh $CHK $S $D/$name.chkf.out $P --follow $D/base.tr:$D/base.out:$lo > /dev/null 2>&1
  cmp -s $D/$name.chk.out $D/$name.chkf.out || { echo "$PN $S $name: CHECK FAILED (the arm does not play as the base under $lo); skipped"; continue; }
  t0=$(date +%s)
  # RCHUNK=K (2026-11-24, opt-in, default 0 = one process): the arm runs as chunks of K games with --first, one fresh process
  # each, so a process stays young (anon grows with process age: 1.76 GB at 31 s, 4.4 to 4.6 GB after hours). --first keeps the
  # absolute game number, also in the --follow trace, so the chunks concatenated are the one run.
  armrun() { if [ "${RCHUNK:-0}" -gt 0 ]; then : > $D/$name.part.out; local k=0
      while [ $k -lt $G ]; do local n=$(( G - k < RCHUNK ? G - k : RCHUNK ))
        PLAYER_DROP="$drop" bash runs/player.sh $n $S $D/$name.c.out $P --first $k --follow $D/base.tr:$D/base.out:$lo > /dev/null 2>&1 || return 1
        cat $D/$name.c.out >> $D/$name.part.out; k=$(( k + n )); done; rm -f $D/$name.c.out; cp $D/$name.c.log $D/$name.part.log 2>/dev/null; return 0
    else PLAYER_DROP="$drop" bash runs/player.sh $G $S $D/$name.part.out $P --follow $D/base.tr:$D/base.out:$lo > /dev/null 2>&1; fi; }
  armrun && [ $(wc -l < $D/$name.part.out) -eq $G ] \
    && { mv $D/$name.part.out $D/$name.out; mv $D/$name.part.log $D/$name.log; echo "$PN $S $name (drop $drop, follow from $lo): $(( $(date +%s) - t0 )) s ($(date +%H:%M)), check of $CHK games passed"; } \
    || echo "$PN $S $name: failed ($D/$name.part.log)"
done
echo "slot exit $(date +%H:%M)"
