#!/bin/bash
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_casc
/home/amipo/workspace/Glass-of-water/g2048/target/release/survprobe $D/boards.trace 32640 99999 200 4,6,8,10 > $D/sp_casc.txt 2>&1
/home/amipo/workspace/Glass-of-water/g2048/target/release/survprobe $D/boards.trace 24576 32640 200 4,6,8,10 > $D/sp_mid.txt 2>&1
