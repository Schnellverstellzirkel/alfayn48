#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
r=$(target/release/rails 2000 1900 --v 30 --ahead 4 --no4 2 --msmooth 1000 2>&1 | grep -E "reach  2048|reach  4096|reach  8192|reach 16384|reach 32768|mean length" | tr -s ' ' | tr '\n' ' '); echo "[2000 1900 --ahead 4 --no4 2 --msmooth 1000] $r" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/v30.out
