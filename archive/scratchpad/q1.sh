#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048
$S/runvar.sh v0
echo "### build v2"; date
( time CARGO_TARGET_DIR=$PWD/target_opt/v2 RUSTFLAGS="-C target-cpu=native" taskset -c 2,3 cargo build --release -j2 --config 'profile.release.lto="fat"' --config 'profile.release.codegen-units=1' --config 'profile.release.panic="abort"' --bin luck --bin minifree --bin tb2 ) 2>&1 | tail -6
$S/runvar.sh v2
date
