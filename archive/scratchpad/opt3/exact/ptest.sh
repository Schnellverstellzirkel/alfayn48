#!/bin/bash
# data agent 2026-11-25 23:50: repr_blkuprobe against blku on a tiny late solve (G = 8 from 32700, arrangements seen 20,000 times)
cd /home/amipo/workspace/Glass-of-water/g2048
A="8 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/traces3.bin --smin 32700 --min 20000 --dup 10 --u16 --probe /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/exact/t3_400k.u64"
/usr/bin/time -f "%e s %M KB" target/release/blku $A /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/exact/ref_probe.txt 2>&1 | grep -E "listed|states|probe|solved|KB" | cut -c1-200
/usr/bin/time -f "%e s %M KB" target/release/repr_blkuprobe $A --probebin /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/exact/new_probe.bin 2>&1 | grep -E "listed|states|probe|solved|KB" | cut -c1-200
python3 -c "
import numpy as np
r = {int(l.split()[0], 16): float(l.split()[1]) for l in open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/exact/ref_probe.txt')}
n = np.fromfile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/exact/new_probe.bin', dtype=np.dtype([('b','<u8'),('v','<f4')]))
d = [abs(r[int(b)] - float(v)) for b, v in zip(n['b'], n['v'])]
print(len(r), 'reference values,', len(n), 'new; max abs diff %.2e' % max(d), 'mean value %.5f' % n['v'].mean())"
