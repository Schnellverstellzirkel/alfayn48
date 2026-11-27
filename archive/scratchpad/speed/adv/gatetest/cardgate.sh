#!/bin/bash
# runs/cardgate.sh room | hold PID: the card gate of runs/player.sh (architecture agent 2026-11-27 05:30, coordinator's order after
# the card idled 21% of 03:30 to 05:14). Only a card client that starts (a newcomer, --gpuflight) runs it, under the flock
# runs/q/cardnew.lock that player.sh takes; clients already on the card never take the lock. It changes no bytes.
#   room: wait until the card has PLAYER_CARDROOM MiB free (default 1000, the planner's 700 + 300), at most PLAYER_CARDWAIT s
#         (default 3600), then go on; a client on the card whose buffers grow (stack5 chunks reach 1 to 2 GiB) is then not
#         starved by the next chunk of another job (03:58: seed 5 chunk 500 waited 900 s for 64 MiB and failed, 56 min lost)
#   hold: keep the lock (fd 9, inherited) until a child of PID shows on the card, then 30 s more, at most 300 s, so the next
#         newcomer measures the room after this one took its share
case $1 in
room) t0=$(date +%s); lim=${PLAYER_CARDWAIT:-3600}; need=${PLAYER_CARDROOM:-1000}; fr=""
  while :; do fr=$(timeout 20 nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits 2>/dev/null | head -1 | tr -dc 0-9)
    [ -z "$fr" ] && break; [ "$fr" -ge "$need" ] && break; [ $(( $(date +%s) - t0 )) -ge "$lim" ] && break; sleep 10; done
  echo "player: card gate: ${fr:-?} MiB free after $(( $(date +%s) - t0 )) s (needs $need) at $(date +%H:%M:%S)" >&2;;
hold) P=$2; t0=$(date +%s)
  while [ $(( $(date +%s) - t0 )) -lt 300 ] && kill -0 "$P" 2>/dev/null; do
    a="|$(timeout 20 nvidia-smi --query-compute-apps=pid --format=csv,noheader 2>/dev/null | tr -d ' ' | tr '\n' '|')"
    for x in $(pgrep -P "$P"); do case "$a" in *"|$x|"*) sleep 30; exit 0;; esac; done; sleep 5; done;;
esac
exit 0
