#!/bin/bash
# runs/gpuw_server.sh start|stop|status|path KEY   (data agent, 2026-11-23)
#
# One copy of a network's weights on the card, shared by every card job of that network through CUDA IPC
# (src/repr_gpushare.rs, G2048_GPUW). The planner (runs/q.py, --gshared KEY:MIB) runs `start KEY` before the first
# client of KEY and `stop KEY` after the last one. A client finds the weights with G2048_GPUW=$(runs/gpuw_server.sh path KEY)
# and waits for them itself (G2048_GPUWAIT seconds). It then checks every weight against its own file and panics on
# any difference, so a wrong or stale copy can never change a result, only stop the job.
#
#   start KEY   returns at once. Exit 0 if the server of KEY is up or is starting. The server runs as the transient
#               user service g2048-gpuw-KEY.service (its own cgroup, MemoryMax below), outside every job's scope.
#   stop KEY    asks the server to free the card (stop file), waits up to 30 s, then stops the unit. Exit 0.
#   status KEY  exit 0 when the unit is active; prints "ready" once the handle file is written (weights on the card),
#               "loading" before that. Exit 1 when no server runs.
#   path KEY    prints the handle path a client sets as G2048_GPUW.
#
# Measured 2026-11-23 (data_1123_040254): f94 (5632 MiB) goes on the card in 4.9 s; the server holds 5765 MiB of the
# card; a client at G2048_GPUCHUNK=131072 adds about 520 MiB. The server reads the file through a 64 MiB buffer and
# drops its page cache after the upload (posix_fadvise DONTNEED), so its host memory is the CUDA context plus the buffer.
set -u
cd "$(dirname "$0")/.." || exit 2
CMD=${1:-}; KEY=${2:-}
case "$KEY" in
  f94) NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin ;;
  *) echo "gpuw_server.sh: unknown KEY '$KEY' (known: f94)" >&2; exit 2 ;;
esac
DIR=/dev/shm/g2048-gpuw                  # tmpfs: a handle cannot outlive a reboot, and neither can the card copy
H=$DIR/$KEY.h; STOP=$DIR/$KEY.stop; LOG=$DIR/$KEY.log
UNIT=g2048-gpuw-$KEY.service
BIN=${GPUW_BIN:-$PWD/target/release/repr_gpushare}
MEMMAX=${GPUW_MEMMAX:-2G}
active() { systemctl --user is-active --quiet "$UNIT"; }
case "$CMD" in
  path) echo "$H" ;;
  status)
    if active; then [ -s "$H" ] && echo ready || echo loading; exit 0; fi
    echo down; exit 1 ;;
  start)
    active && exit 0
    [ -x "$BIN" ] || { echo "gpuw_server.sh: no server binary $BIN (cargo build --release --bin repr_gpushare)" >&2; exit 2; }
    [ -r "$NET" ] || { echo "gpuw_server.sh: cannot read $NET" >&2; exit 2; }
    mkdir -p "$DIR"; rm -f "$H" "$STOP"                       # a handle left by a dead server must not be opened
    systemctl --user reset-failed "$UNIT" 2>/dev/null
    systemd-run --user --quiet --unit="$UNIT" --collect -p MemoryMax="$MEMMAX" -p Nice=10 \
      --working-directory="$PWD" -p StandardOutput=append:"$LOG" -p StandardError=append:"$LOG" \
      "$BIN" servenet "$NET" "$H" "$STOP" || exit 1
    exit 0 ;;
  stop)
    active || { rm -f "$H"; exit 0; }
    mkdir -p "$DIR"; touch "$STOP"
    for _ in $(seq 150); do active || break; sleep 0.2; done
    active && systemctl --user stop "$UNIT"
    rm -f "$H" "$STOP"; exit 0 ;;
  *) echo "usage: runs/gpuw_server.sh start|stop|status|path KEY" >&2; exit 2 ;;
esac
