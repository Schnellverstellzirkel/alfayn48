#!/bin/bash
# the morning code (--slow, the reference path) against the binary of now on the same games, 3 tiles ahead with every tile
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
for m in "" "--slow"; do /usr/bin/time -f "rails_now 6 games --ahead 3 $m: %e s wall, %U s user" ./rails_now 6 9 --v 13 --ahead 3 --w11 0 --margin 1000 $m > morning_${m:-fast}.out; done
cmp -s morning_fast.out morning_--slow.out && echo "same output with and without --slow"
for m in "" "--slow"; do /usr/bin/time -f "rails_now 40 games --ahead 2 $m: %e s wall, %U s user" ./rails_now 40 9 --v 13 --ahead 2 --w11 0 --margin 1000 $m > /dev/null; done
