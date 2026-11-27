#!/bin/bash
# techA/surv/aspmem.sh FLIGHT GAMES: memory of asp0 with FLIGHT games in flight; the first 16 rows must equal check 2's rows
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; O=/mnt/steamlibrary/g2048math/techA/surv/p2; P=/mnt/steamlibrary/g2048math/pools/own/own16384.bin
read -r BO BT < <(python3 runs/sched/bases.py find $P 2 5928) || { echo "no base"; exit 3; }
export PLAYER_BIN=/mnt/steamlibrary/g2048math/techA/luck_t3p PLAYER_CONF=/mnt/steamlibrary/g2048math/techA/surv/flight.conf ASP_FLIGHT=$1
bash runs/player.sh $2 2 $O/mem$1.out $P --aftershock 16384:31744:40:0:0 --follow $BT:$BO:16384 > /dev/null 2>&1
cmp -s <(head -16 $O/mem$1.out) $O/chkf.out && echo "bytes: the first 16 rows equal check 2" || echo "BYTES DIFFER"
grep -o "VmHWM.*\|game tables[^;]*\|[0-9.]* s per game per core" $O/mem$1.log
