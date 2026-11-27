#!/bin/bash
# memcard.sh UNTIL_EPOCH (architecture agent, 2026-11-21): memory of the live flight player (copy of runs/player.conf of 21:40) with the
# scratch build luck_mem (live tree of 21:39 + G2048_NETDROP, G2048_TSHRINK, G2048_TCLEAR and a memory line), 500 games from an empty
# board, seed 30001, against p4s_30001.out. A sampler reads /proc every 15 s: RssAnon, the f94 mapping's Rss, the malloc arenas' Rss.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; END=$1
P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live2.conf PLAYER_BIN=$N/luck_mem
left() { echo $(( END - $(date +%s) )); }
for spec in "m_base:" "m_drop:G2048_NETDROP=1" "m_all:G2048_NETDROP=1 G2048_TSHRINK=1 MALLOC_MMAP_THRESHOLD_=131072" "m_all16k:G2048_NETDROP=1 G2048_TSHRINK=1 MALLOC_MMAP_THRESHOLD_=131072 G2048_TCLEAR=16384"; do
  T=${spec%%:*}; E=${spec#*:}; [ $(left) -lt 700 ] && { echo "$T skipped: $(left) s left"; continue; }
  ( while sleep 15; do p=$(pgrep -x luck_mem | head -1); [ -z "$p" ] && continue
      a=$(awk '/RssAnon/{print int($2/1024)}' /proc/$p/status 2>/dev/null); f=$(python3 -I $N/anonmap.py $p 2>/dev/null | awk '/f94/{print $(NF-2)} /64 MB arena/{printf "arena%s ", $(NF-2)}' | tr '\n' ' ')
      echo "$(date +%T) anon $a MB | $f"; done ) > $N/${T}.samples 2>&1 & SP=$!
  env $E timeout $(( $(left) - 5 )) /usr/bin/time -f "$T ($E): %e s wall, %U s user, %M kB max resident" bash runs/player.sh 500 30001 $N/$T.out $P/pool_start.bin 2>&1 | grep -E "wall|panicked|failed"
  kill $SP 2>/dev/null; grep -h "memory (architecture\|server busy" $N/$T.log | sed 's/.*the server busy/server busy/' | cut -c1-330
  awk '{print $3}' $N/${T}.samples | sort -n | tail -1 | sed 's/^/largest RssAnon sample (MB): /'; tail -2 $N/${T}.samples
  cmp -s $P/p4s_30001.out $N/$T.out && echo "$T: same bytes as p4s_30001" || echo "$T: DIFFERENT from p4s_30001"; done
