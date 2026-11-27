#!/bin/bash
exec strace -f -tt -e trace=execve,clone3 -o /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/start3.strace /home/amipo/workspace/Glass-of-water/g2048/target_speed/release/luck "$@"
