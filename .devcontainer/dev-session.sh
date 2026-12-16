#!/bin/bash
# The tmux session `make dev` attaches to, run inside the long-lived dev
# container. Attaches if the session already exists; otherwise lays it out:
#
#   +----------------------+-------------+
#   |                      |             |
#   |  nvim                |  claude     |
#   |                      |             |
#   +----------------------+             |
#   |  shell (builds, run) |             |
#   +----------------------+-------------+
#
# Each pane starts as a shell with its command typed in, so quitting nvim or
# claude leaves a prompt there instead of closing the pane.
set -euo pipefail

session=dev
dir=$(pwd)

if ! tmux has-session -t "$session" 2>/dev/null; then
    tmux new-session -d -s "$session" -n main -c "$dir"
    editor=$(tmux display-message -p -t "$session:main" '#{pane_id}')
    claude=$(tmux split-window -h -l 40% -t "$editor" -c "$dir" -P -F '#{pane_id}')
    shell=$(tmux split-window -v -l 25% -t "$editor" -c "$dir" -P -F '#{pane_id}')
    tmux send-keys -t "$editor" nvim Enter
    tmux send-keys -t "$claude" claude Enter
    tmux select-pane -t "$shell" -T build
    tmux select-pane -t "$editor"
fi

exec tmux attach-session -t "$session"
