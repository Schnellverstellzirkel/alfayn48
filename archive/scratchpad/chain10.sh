#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
run() { n=$1; s=$2; shift 2; t0=$(date +%s); r=$(target/release/rails $n $s --v 30 "$@" 2>/dev/null | grep -E "reach  2048|reach  4096|reach  8192|reach 16384|reach 32768|mean length" | tr -s ' ' | tr '\n' ' '); echo "[$n $s $*] $r $(( $(date +%s) - t0 )) s" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pcut.out; }
run 2000 2100 --ahead 6 --pcut 1e-2
run 2000 2101 --ahead 5 --pcut 1e-2
run 500 2102 --ahead 5 --pcut 1e-3
run 500 2103 --ahead 6 --pcut 1e-3
run 2000 2104 --ahead 8 --pcut 1e-2
