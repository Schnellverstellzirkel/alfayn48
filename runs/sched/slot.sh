#!/bin/bash
# runs/sched/slot.sh ROLE SECONDS SCRIPT [VALUE] [QRUN FLAGS...]   (scheduling agent, 2026-11-21)
# A card slot for SCRIPT UNTIL_EPOCH: queued now through runs/qrun.sh ROLE 2 RAM --gpu 6800 --shared f94:6 (the GPU player),
# with UNTIL = its own start + SECONDS, so the slot keeps its full length however long it waits. Value 55 by default:
# after the networks GPU jobs (56), before other jobs. The log is SCRIPT's name with .log, in the same folder: the first line is
# "slot start HH:MM:SS", the last one "slot exit CODE at HH:MM:SS". Runs detached: start it with setsid ... &.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 2
R=$1; SEC=$2; SCR=$3; V=${4:-55}; shift 4 2>/dev/null || shift $#
[ -n "$R" ] && [ -n "$SEC" ] && [ -x "$SCR" -o -f "$SCR" ] || { sed -n '2,6p' "$0"; exit 2; }
LOG=${SCR%.sh}.log
# RAM: 8 GB for a player on runs/player.conf (2026-11-22 06:20: with ENVLAZY, DDLAZY and NETDROP a card player peaks at
# 6.99 GB during load and runs at 1.5 GB after, measured by the networks agent). Card players without the lazy flags peaked
# at 9.2 to 11 GB, so a SCRIPT that names player_frozen.conf (a copy from before 01:12) keeps 11 GB. SLOT_RAM overrides both.
if grep -q "player_frozen" "$SCR" && ! grep -q "LAZY" "$SCR"; then RAM=${SLOT_RAM:-11}; else RAM=${SLOT_RAM:-8}; fi
# SLOT_GSHARE=1 (2026-11-23, the architecture agent): a client of the shared f94 server on the card (runs/gpuw_server.sh):
# --gpu 600 --gshared f94:5800 in place of --gpu 6800 (600 since 08:20: a client holds about 470 MiB). Only for a binary that reads G2048_GPUW (luck_v23, luck_v23x and later);
# an older one uploads its own 5.6 GB beside the server. The planner counts a client at 6800 MiB until it has held its own
# size for 90 s, so a second client starts about 90 s after the first.
if [ "${SLOT_GSHARE:-1}" = 1 ]; then GPUA="--gpu 600 --gshared f94:5800"; else GPUA="--gpu 6800 --oldbin"; fi   # default 1 since 08:20; SLOT_GSHARE=0 for a frozen arm on an older binary
runs/qrun.sh $R 2 $RAM $GPUA --shared f94:6 --value $V "$@" -- bash -c 'echo "slot start $(date +%T)"; exec bash "$0" $(( $(date +%s) + $1 ))' "$SCR" "$SEC" > "$LOG" 2>&1
echo "slot exit $? at $(date +%T)" >> "$LOG"
