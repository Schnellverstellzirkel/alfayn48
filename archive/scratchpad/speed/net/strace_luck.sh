#!/bin/bash
exec strace -f -tt -e trace=openat,clone3,exit_group -o /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/start2.strace /home/amipo/workspace/Glass-of-water/g2048/target_speed/release/luck "$@"
