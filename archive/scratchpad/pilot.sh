cd /home/amipo/workspace/Glass-of-water/g2048
while kill -0 3108362 2>/dev/null; do sleep 20; done
python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ftlabel_pre.py > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pre_lab_stats.txt 2>&1 || exit 1
for a in "p1 pre_lab_tr_dis.bin" "p2 pre_lab_tr_all.bin"; do set -- $a
runs/qrun.sh net 4 7 -- env G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 /mnt/steamlibrary/g2048math/tgt_net/release/distill /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/$2 /mnt/steamlibrary/g2048math/distill/ft/$1.bin --rel --eta 0.01 --epochs 2 --holdfile /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pre_lab_ho.bin > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pilot_$1.txt 2>&1
done
