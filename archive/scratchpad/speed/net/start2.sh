#!/bin/bash
# start2.sh: which files the whole player opens, and when (strace of openat only), on 1 game of the CPU path
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
cat > $N/strace_luck3.sh <<EOS
#!/bin/bash
exec strace -f -tt -e trace=execve,clone3 -o $N/start3.strace /home/amipo/workspace/Glass-of-water/g2048/target_speed/release/luck "\$@"
EOS
chmod +x $N/strace_luck3.sh
PLAYER_FLIGHT=0 PLAYER_BIN=$N/strace_luck3.sh bash runs/player.sh 1 31 $N/start2.out $M/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4 > /dev/null 2>&1
