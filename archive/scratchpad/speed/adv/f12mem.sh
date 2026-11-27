#!/bin/bash
# architecture agent 2026-11-25: memory of the free12 arm against the base, 256 roots, FLIGHT 1024 and 512
A=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv; B=$A/luck_v35c; ST=/mnt/steamlibrary/g2048math/mstore/f12_r0_best.cs
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_U6LOG G2048_F12
for arm in base F1 F1f512; do F=""; C=runs/player.conf; [ $arm != base ] && F=$ST; [ $arm = F1f512 ] && C=runs/sched/player_f512.conf
  ( while sleep 2; do p=$(pgrep -f "luck_v35c.*f12m_$arm.out" | head -1); [ -n "$p" ] && grep -h VmRSS /proc/$p/status; done ) > $A/f12m_$arm.rss 2>/dev/null & W=$!
  G2048_F12=$F PLAYER_CONF=$C PLAYER_BIN=$B bash runs/player.sh 256 61125 $A/f12m_$arm.out $A/f12_r256.bin | tail -1; kill $W
  echo "$arm: $(grep -h "VmHWM\|G2048_F12:" $A/f12m_$arm.log | cut -c1-160 | tr '\n' ' ') | sampled RSS max $(awk '{print $2}' $A/f12m_$arm.rss | sort -n | tail -1) kB"; done
