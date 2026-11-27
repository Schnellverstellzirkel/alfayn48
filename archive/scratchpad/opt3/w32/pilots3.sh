#!/bin/bash
# data agent 2026-11-26 21:00: sizing pilots of late windows of the stage after 31744 (roots from the base games at 32512 and 32256), then the
# full window from the 31744 arrivals at deeper floors. Shallow first, so a memory kill leaves the earlier reads.
bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/w32/pilot2.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/w32/roots32512.bin 16:25 16:27 16:29
bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/w32/pilot2.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/w32/roots32256.bin 16:25 16:27 16:29
bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/w32/pilot.sh 256:27 1024:29
