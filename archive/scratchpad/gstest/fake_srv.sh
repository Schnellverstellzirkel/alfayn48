#!/bin/bash
CMD=$1; KEY=$2; UNIT=g2048-gpuw-$KEY.service
echo "$(date +%T) $CMD $KEY" >> $(dirname $0)/srv.log
case $CMD in
  start) systemctl --user is-active --quiet $UNIT && exit 0; systemctl --user reset-failed $UNIT 2>/dev/null; systemd-run --user --quiet --unit=$UNIT --collect -p MemoryMax=2G sleep 900; exit $? ;;
  stop) systemctl --user stop $UNIT; exit 0 ;;
  status) systemctl --user is-active --quiet $UNIT && { echo ready; exit 0; }; echo down; exit 1 ;;
esac
