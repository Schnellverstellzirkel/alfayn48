#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/exv
for xs in 1 2 3; do python3 $S/head2.py $S $xs $S/spawn.u64 $S/spawn_h$xs.f32 || exit 1; done
