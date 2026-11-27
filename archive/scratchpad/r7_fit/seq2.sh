#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/r7_fit
$S/one.sh n7zm1 ntrain=1e7 init=0 mode=1
$S/one.sh n7zm2 ntrain=1e7 init=0 mode=2
$S/one.sh n7zr1 ntrain=1e7 init=0 a0=1 a1=0.1
$S/one.sh n7zr2 ntrain=1e7 init=0 a0=0.2 a1=0.02
