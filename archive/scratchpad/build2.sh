#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
cargo build --release --bin luck --bin repr_trace --bin repr_zprobe --bin repr_zconv --bin repr_zblock --bin luckcol --bin tdlines --target-dir target_data2 2>&1 | grep -E "^(error|warning)|^  -->|Finished" | head -40
