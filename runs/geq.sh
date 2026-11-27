#!/bin/bash
# The evaluation queue: one evaluation at a time, each waits for GPU memory (ge2.sh).
exec flock /home/amipo/workspace/Glass-of-water/g2048/runs/geq.lock /home/amipo/workspace/Glass-of-water/g2048/runs/ge2.sh "$@"
