#!/bin/bash
# srvtest.sh: G2048_SERVERS=2 then 3 on the cores of this job (srvtest1.sh each), live player, 500 games from empty, against p4s_30001
bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/srvtest1.sh s2c$1 2; bash /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net/srvtest1.sh s3c$1 3
