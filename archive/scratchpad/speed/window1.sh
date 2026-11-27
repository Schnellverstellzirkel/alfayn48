#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
t() { n=$1; shift; /usr/bin/time -f "$n: %e s wall, %U s user" "$@" > /dev/null; }
t "ref   1000 games ahead 2" ./rails_ref 1000 9 --v 13 --ahead 2 --w11 0 --margin 1000
t "cache 1000 games ahead 2" ./rails_w 1000 9 --v 13 --ahead 2 --w11 0 --margin 1000
t "cache 1000 games ahead 2" ./rails_w 1000 9 --v 13 --ahead 2 --w11 0 --margin 1000
t "cache  400 games ahead 3" ./rails_w 400 9 --v 13 --ahead 3 --w11 0 --margin 1000
t "cache  200 games ahead 4 --no4 2" ./rails_w 200 9 --v 13 --ahead 4 --no4 2 --w11 0 --margin 1000
