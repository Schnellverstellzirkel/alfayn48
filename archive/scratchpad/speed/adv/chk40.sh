#!/bin/bash
# architecture agent 2026-11-26 09:15: byte checks of luck_v40c (repo luck.rs 2a0328b7: luck_v38's ENVUM through uadv, tech A's S3VETO).
# (1) live conf: luck_v26's out (64 games from empty seed 81). (2) stack1 and (3) stack2 confs: luck_v38's out (chk39's 64 games).
# (4) tech A's s3veto.conf (luck_s3) on games 0 to 99 of seed 1, replayed from the base trace to 16384 (6 fired games): the first 100
# lines of tech A's s3_on/s1_0.out and the same s3veto fire lines. (5) player_stack3.conf and player_stack3n.conf: 64 games, fires counted.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; B=$A/luck_v40c; M=/mnt/steamlibrary/g2048math; TA=$M/techA/win16
TB=$M/traces/base/c_a81d905e0877_empty_4000
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM G2048_ENVUMT G2048_S3VETO G2048_DEATHVETOHI G2048_DVLOG
PLAYER_CONF=$A/player_f256.conf PLAYER_BIN=$B bash runs/player.sh 64 81 $A/k40_live.out "" > /dev/null; cmp $A/k_live_v26.out $A/k40_live.out && echo "chk40: live conf: the same out as luck_v26"
PLAYER_CONF=runs/player_stack1_f256.conf PLAYER_BIN=$B bash runs/player.sh 64 81 $A/k40_s1.out "" > /dev/null; cmp $A/k39_81_s1.out $A/k40_s1.out && echo "chk40: stack1 conf: the same out as luck_v38"
PLAYER_CONF=runs/player_stack2_f256.conf PLAYER_BIN=$B bash runs/player.sh 64 81 $A/k40_s2.out "" > /dev/null; cmp $A/k39_81_s2.out $A/k40_s2.out && echo "chk40: stack2 conf: the same out as luck_v38"
PLAYER_CONF=$TA/s3veto.conf PLAYER_BIN=$B bash runs/player.sh 100 1 $A/k40_s3.out "" --first 0 --follow ${TB}_1.tr:${TB}_1.out:16384 > /dev/null
cmp <(head -100 $TA/s3_on/s1_0.out) $A/k40_s3.out && echo "chk40: s3veto.conf, games 0 to 99 of seed 1: the same out as tech A's luck_s3"
cmp -s <(head -100 $TA/s3_on/s1_0.out) $A/k40_s3.out || { PLAYER_CONF=$TA/s3veto.conf bash runs/player.sh 100 1 $A/k40_s3ref.out "" --first 0 --follow ${TB}_1.tr:${TB}_1.out:16384 > /dev/null; cmp $A/k40_s3ref.out $A/k40_s3.out && echo "chk40: s3veto.conf, games 0 to 99: the same out as luck_s3 run on the same 100 games"; }
diff <(grep -h "^s3veto" $TA/s3_on/s1_0.log | awk '$2 < 100' | sort) <(grep -h "^s3veto" $A/k40_s3.log | sort) > /dev/null && echo "chk40: the same $(grep -c '^s3veto' $A/k40_s3.log) s3veto fires as luck_s3 in games 0 to 99"
grep -h "G2048_S3VETO" $A/k40_s3.log | cut -c1-160
for c in stack3 stack3n; do PLAYER_CONF=runs/player_$c.conf PLAYER_BIN=$B bash runs/player.sh 64 81 $A/k40_$c.out "" > /dev/null; echo "chk40: $c: $(grep -h 'G2048_S3VETO' $A/k40_$c.log | cut -c8-120) | $(grep -h '^luck |.*32768' $A/k40_$c.log | grep -o '32768 [0-9.]*%')"; done
echo "chk40 end $(date +%H:%M)"
