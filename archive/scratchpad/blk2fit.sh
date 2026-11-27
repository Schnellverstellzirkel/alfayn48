#!/bin/bash
# blk2fit.sh (networks agent 2026-11-22): the three block fits in one heavy job, copy-on-write (G2048_TDCOW=1, data agent: peak 6.0 GB,
# same bytes as dense). blk2a = d8 + d4 + A's arms + our games; blk2b = d8 + A's arms + our games; blk2c = d8 + our games only
# (THEORY 9.57). The first try (05:45) died at its 8 GB cap in 12 s, dense load plus the write.
export G2048_TDCOW=1
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
bash $S/blk2w.sh
bash $S/blk2c.sh
