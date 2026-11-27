# filler4.sh (networks agent 2026-11-23 08:25): filler3 under the new card rule (live player.conf BIN luck_v23 shares the f94 server). Old header: rung-4 whole-player fillers from empty (pool_start.bin, as the headline), luck_v22p via runs/player.conf, traced, seeds 30018 up
cd /home/amipo/workspace/Glass-of-water/g2048
sd=30018
while true; do
  free=$(df --output=avail -BG /mnt/steamlibrary | tail -1 | tr -dc 0-9); [ "$free" -lt 40 ] && { echo "$(date +%H:%M) stop: $free GB free" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/filler3.log; break; }
  [ -s /mnt/steamlibrary/g2048math/traces/r4p_s$sd.out ] && { sd=$((sd+1)); continue; }
  runs/qrun.sh net 2 4 --filler --gpu 600 --gshared f94:5800 --shared f94:6 -- env G2048_HUGE=0 bash runs/player.sh 500 $sd /mnt/steamlibrary/g2048math/traces/r4p_s$sd.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pool_start.bin --trace /mnt/steamlibrary/g2048math/traces/r4p_s$sd.bin --tracex > /dev/null 2>&1
  echo "$(date +%H:%M) seed $sd $(grep -h '^32768' /mnt/steamlibrary/g2048math/traces/r4p_s$sd.log | tail -1 | cut -c1-90)" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/filler3.log
  [ -s /mnt/steamlibrary/g2048math/traces/r4p_s$sd.out ] || { echo "$(date +%H:%M) seed $sd failed, stop" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/filler3.log; break; }
  sd=$((sd+1))
done
