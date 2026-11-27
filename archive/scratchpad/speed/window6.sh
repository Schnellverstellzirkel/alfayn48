#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed
for b in rails_c12 rails_c10 rails_c11 rails_c13 rails_c12; do /usr/bin/time -f "$b 5 tiles ahead --no4 2, 100 games: %e s wall, %U s user" ./$b 100 9 --v 13 --ahead 5 --no4 2 --w11 0 --margin 1000 > w6_$b.out; done
for b in rails_c12 rails_c10 rails_c11 rails_c13; do /usr/bin/time -f "$b 3 tiles ahead --no4 2, 600 games: %e s wall, %U s user" ./$b 600 9 --v 13 --ahead 3 --no4 2 --w11 0 --margin 1000 > w6b_$b.out; done
for b in rails_c10 rails_c11 rails_c13; do cmp -s w6_rails_c12.out w6_$b.out && cmp -s w6b_rails_c12.out w6b_$b.out && echo "$b: same output as rails_c12"; done
