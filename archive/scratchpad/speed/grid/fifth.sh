#!/bin/bash
# arm G on the forty-stage table: six tiles with 1e-2 and --pcuttight 1 (coordinator's order of 08:27: G before F)
cd /home/amipo/workspace/Glass-of-water/g2048; export BE=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/BE40.txt TAB=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/e40_f.bin
ST="s24576:1 s28672:2 s30720:2 s31744:1 e15:2"; PO="--poolmin 14 --poolmax 14"
/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/armz.sh q40 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tp/rails_tight 200 77 "$ST" "$PO" "tightG=--ahead 6 --pcut 1e-2 --pcuttight 1"
