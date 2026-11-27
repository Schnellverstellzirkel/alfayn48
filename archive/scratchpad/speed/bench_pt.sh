#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
echo "== merged binary of now (cache and specialised copies)"; runs/speed_bench_rails.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_now 48 24 12
echo "== reference of 20:53 (fast path, no cache)"; runs/speed_bench_rails.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_ref 12 4 0
