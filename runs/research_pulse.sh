#!/bin/bash
# Research pulse: the automatic reminder asked for by the user on 2026-11-13 ("find a way to remind yourself that
# works better"). Called by Claude Code hooks (.claude/settings.local.json) with the hook input as JSON on stdin.
#   PostToolUse: at most once every 15 minutes, prints the head of RESEARCH_BOARD.md and the state of the machine
#                as additional context for the model.
#   Stop:        when runs/research_pulse is older than 25 minutes, blocks the end of the turn once with the same
#                text. The model must check every front, refill the agents, and then `touch runs/research_pulse`.
# Outside this project the script prints nothing.
G=/home/amipo/workspace/Glass-of-water/g2048
in=$(cat)
ev=$(printf '%s' "$in" | jq -r '.hook_event_name // empty' 2>/dev/null)
cwd=$(printf '%s' "$in" | jq -r '.cwd // empty' 2>/dev/null)
active=$(printf '%s' "$in" | jq -r '.stop_hook_active // false' 2>/dev/null)
agent=$(printf '%s' "$in" | jq -r '.agent_id // empty' 2>/dev/null)
case "$cwd" in /home/amipo/workspace/Glass-of-water*) ;; *) exit 0 ;; esac
[ -n "$agent" ] && exit 0
[ -e "$G/runs/research_paused" ] && exit 0     # the user paused the research (2026-11-13 17:27): no reminders                      # subagents are not reminded: the reminder is for the main session
now=$(date +%s)
age() { if [ -e "$1" ]; then echo $(( (now - $(stat -c %Y "$1")) / 60 )); else echo 9999; fi; }
text() {
  # short form since 2026-11-13 05:10 (tokens are scarce): the full head is in RESEARCH_BOARD.md
  echo "Board rules: never idle, never narrow, every front A to H has live work (planner jobs or my hands), no subagent fanout."
  echo "Now $(date '+%H:%M'). Last full check of the fronts (runs/research_pulse): $(age "$G/runs/research_pulse") min ago. Last journal entry: $(age "$G/JOURNAL.md") min ago."
  echo "Planner: $(cd "$G" && timeout 5 python3 runs/q.py status 2>/dev/null | head -n 1 | cut -c1-150)"
  echo "GPU: $(timeout 5 nvidia-smi --query-gpu=utilization.gpu,memory.used --format=csv,noheader 2>/dev/null)"
  echo "Now: give idle cores and the GPU a job, read finished results, journal them, update the board table, touch runs/research_pulse."
}
if [ "$ev" = "Stop" ]; then
  [ "$active" = "true" ] && exit 0
  if [ "$(age "$G/runs/research_pulse")" -ge 25 ]; then
    jq -n --arg r "RESEARCH PULSE (stop refused once). $(text)" '{decision: "block", reason: $r}'
  fi
  exit 0
fi
if [ "$ev" = "PostToolUse" ]; then
  last=$G/runs/.pulse_last
  if [ "$(age "$last")" -ge 30 ]; then
    touch "$last"
    jq -n --arg r "RESEARCH PULSE (automatic, every 15 minutes). $(text)" '{hookSpecificOutput: {hookEventName: "PostToolUse", additionalContext: $r}}'
  fi
fi
exit 0
