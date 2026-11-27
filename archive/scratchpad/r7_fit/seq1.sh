#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r7_fit
$S/one.sh n7a ntrain=1e7
$S/one.sh n7z ntrain=1e7 init=0
$S/one.sh nallz init=0
$S/one.sh nall
