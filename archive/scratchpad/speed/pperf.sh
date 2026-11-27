#!/bin/bash
# the player of runs/player.conf with games in flight, without the second luck column, lazy network: where the CPU time goes
cd /home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
cat > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/perfluck.sh <<EOS
#!/bin/bash
exec perf record -o /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/pp.perf -F 1200 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_t6 "\$@"
EOS
chmod +x /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/perfluck.sh
PLAYER_BIN=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/perfluck.sh /usr/bin/time -f "%e s wall, %U s user, %S s sys" bash runs/player.sh 64 31 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/pperf.out $M/pools/leaf_f94_16384.bin --lazy --plyempty 0:4,1:4 --gpuflight 256 2>&1 | grep -E "wall|gpuflight|per game" | cut -c1-220
grep "gpuflight:" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/pperf.log | cut -c1-200
perf report -i /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/pp.perf --stdio --no-children --sort dso,symbol 2>/dev/null | grep -E "^ +[0-9]+\.[0-9]+%" | head -32 | cut -c1-140
