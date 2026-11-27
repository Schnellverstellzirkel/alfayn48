#!/bin/bash
# quiet-machine benchmark: reference against a new binary, 16 threads
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
t() { /usr/bin/time -f "%e s wall, %U s user" "$@" > /dev/null; }
for b in rails_ref $1; do
  echo "$b 1000 games ahead 2:"; t ./$b 1000 9 --v 13 --ahead 2 --w11 0 --margin 1000
  echo "$b 1000 games ahead 2 (again):"; t ./$b 1000 9 --v 13 --ahead 2 --w11 0 --margin 1000
  echo "$b 160 games ahead 3:"; t ./$b 160 9 --v 13 --ahead 3 --w11 0 --margin 1000
done
