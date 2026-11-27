#!/bin/bash
# architecture agent 2026-11-25: byte check of luck_v34c (G2048_U6LOG) against luck_v26 under the live conf, 64 games seed 81:
# flag off (out), flag on (out and trace), and f512 flag on (out); then the records against the trace
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math; L=$A/u6chk
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_U6LOG; rm -rf "${A:?}/u6chk"; ok=0
t0=$(date +%s); PLAYER_BIN=$A/luck_v34c bash runs/player.sh 64 81 $A/k34_off.out "" | tail -1; t1=$(date +%s)
cmp $A/k_live_v26.out $A/k34_off.out && ok=$((ok+1)) && echo "live, flag off: same out as luck_v26 ($((t1 - t0)) s)"
PLAYER_BIN=$M/bin/luck_v26 bash runs/player.sh 64 81 $A/k34_v26t.out "" --trace $A/k34_v26.tr --tracex | tail -1
t0=$(date +%s); G2048_U6LOG=$L/live PLAYER_BIN=$A/luck_v34c bash runs/player.sh 64 81 $A/k34_on.out "" --trace $A/k34_on.tr --tracex | tail -1; t1=$(date +%s)
cmp $A/k_live_v26.out $A/k34_on.out && ok=$((ok+1)) && echo "live, flag on: same out as luck_v26 ($((t1 - t0)) s)"
cmp $A/k34_v26.tr $A/k34_on.tr && ok=$((ok+1)) && echo "live, flag on: same trace as luck_v26"
PLAYER_CONF=runs/sched/player_f512.conf G2048_U6LOG=$L/f512 PLAYER_BIN=$A/luck_v34c bash runs/player.sh 64 81 $A/k34_f512.out "" | tail -1
cmp $A/k_f512_v26.out $A/k34_f512.out && ok=$((ok+1)) && echo "f512, flag on: same out as luck_v26"
python3 $A/u6read.py $L/live $A/k34_on.tr | tee $A/k34_read.txt; grep -qE "trace check: ([0-9]+) of \1 records" $A/k34_read.txt && ! grep -q " 0 records" $A/k34_read.txt && ok=$((ok+1)); python3 $A/u6read.py $L/f512
cmp <(cat $L/live/u6_*.bin | xxd -p -c16 | sort) <(cat $L/f512/u6_*.bin | xxd -p -c16 | sort) && ok=$((ok+1)) && echo "live and f512 logs: same records"
rm -f "${A:?}/k34_v26.tr" "${A:?}/k34_on.tr"; M=/mnt/steamlibrary/g2048math; if [ $ok = 6 ]; then cp $A/luck_v34c $M/bin/luck_v34.new && mv $M/bin/luck_v34.new $M/bin/luck_v34 && date > $M/u6log/v34.ok && echo "chk34: 6 of 6 passed, luck_v34 installed, the filler logs from its next chunk"; else echo "chk34: FAILED ($ok of 6)"; fi
echo "chk34 end $(date +%H:%M)"
