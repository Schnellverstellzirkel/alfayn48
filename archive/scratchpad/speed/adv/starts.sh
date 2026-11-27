#!/bin/bash
# architecture agent 2026-11-24: N client starts back to back (256 games from empty, FLIGHT 512, LEV 984, as a base chunk), each
# stopped after 20 s, on the diagnostic client: a start-up failure now prints its card error and exits 3 (124 = stopped by the timer)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=runs/sched/player_f512.conf; unset PLAYER_DROP; N=${1:-40}
for i in $(seq 1 $N); do PLAYER_BIN=$A/luck_t20.sh bash runs/player.sh 256 $i $A/st.out "" --first $((256 * (i % 16))) > /dev/null 2>&1
  e=$(grep -h "card server thread\|cuda:\|panicked\|gpu server stopped" $A/st.log | head -3); echo "start $i $(date +%H:%M:%S): ${e:-no error}"; done
rm -f "${A:?}/st.out" "${A:?}/st.log"
