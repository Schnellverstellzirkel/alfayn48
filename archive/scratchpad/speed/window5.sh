#!/bin/bash
export RAYON_NUM_THREADS=8 PIN="taskset -c 0,2,4,6,8,10,12,14"
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/labrun.sh 1200 f-huge p-huge f-small p-small f-small p-small
