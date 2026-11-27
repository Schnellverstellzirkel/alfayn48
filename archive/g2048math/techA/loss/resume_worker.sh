#!/bin/bash
# resume record worker 1 when lossfind (tech_1124_215640) is no longer running
cd /home/amipo/workspace/Glass-of-water/g2048
until ! python3 runs/q.py status 2>&1 | grep -q "tech_1124_215640_1866271 \[\|tech_1124_215640_1866271 cores"; do sleep 60; done
kill -CONT 3957627 && echo "$(date +%H:%M) resumed 3957627"
