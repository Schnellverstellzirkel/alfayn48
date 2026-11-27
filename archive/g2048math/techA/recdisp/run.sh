#!/bin/bash
# recdisp/run.sh: the record dispatcher emulation over the README-settings traces (rerd, 24 games) and the earlier run (reree, 357).
cd /mnt/steamlibrary/g2048math/techA/recdisp
python3 disp.py rerd_disp.txt rerd_0.trace rerd_1.trace > rerd_disp.log 2>&1
python3 disp.py reree_disp.txt reree_0.trace reree_1.trace reree_2.trace reree_3.trace > reree_disp.log 2>&1
echo "disp done" >> reree_disp.log
