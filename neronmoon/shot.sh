#!/bin/bash
# neronmoon: screenshot the dev build with the user's settings on an invisible Hyprland headless output.
# usage: neronmoon-shot.sh OUT.png [settings-json-overrides] [folder]
set -uo pipefail
out=$1; over=${2:-'{}'}; folder=${3:-$HOME/stuff/dotfiles}
dev=$HOME/.local/opt/rscode-dev
tmp=$(mktemp -d ${TMPDIR:-/tmp}/rscode-shot.XXXX)
mkdir -p "$tmp/User"
cp -L ~/.rscode/User/keybindings.json "$tmp/User/"
jq --argjson o "$over" '. + $o' ~/.rscode/User/settings.json > "$tmp/User/settings.json"
before=$(hyprctl monitors -j | jq -r '.[].name')
hyprctl output create headless >/dev/null
mon=$(comm -13 <(echo "$before" | sort) <(hyprctl monitors -j | jq -r '.[].name' | sort) | head -1)
hyprctl eval "hl.monitor({ output = \"$mon\", mode = \"3456x2234@60\", position = \"99999x0\", scale = 2 })" >/dev/null
sleep 0.5
ws=$(hyprctl monitors -j | jq -r --arg m "$mon" '.[] | select(.name==$m) | .activeWorkspace.id')
hyprctl dispatch "hl.dsp.exec_cmd(\"$dev/rscode --user-data-dir $tmp --extensions-dir ${EXTDIR:-$HOME/.rscode/extensions} --new-window $folder\", { workspace = \"$ws silent\", float = false })" >/dev/null
sleep ${WAIT:-12}
pid=$(hyprctl clients -j | jq -r --argjson ws "$ws" '.[] | select(.workspace.id==$ws) | .pid' | head -1)
# ACTION: hyprctl dispatch expressions separated by ';;', PID replaced by the window's pid.
if [ -n "${ACTION:-}" ]; then
  echo "$ACTION" | sed 's/;;/\n/g' | while read -r a; do hyprctl dispatch "${a//PID/$pid}" >/dev/null; sleep 1.5; done
fi
# HOVER=x,y: the pointer at that point of the window (logical px) for the shot, put back after.
if [ -n "${HOVER:-}" ]; then
  read -r wx wy < <(hyprctl clients -j | jq -r --argjson ws "$ws" '.[] | select(.workspace.id==$ws) | "\(.at[0]) \(.at[1])"' | head -1)
  back=$(hyprctl cursorpos)
  hyprctl dispatch "hl.dsp.cursor.move({ x = $((wx + ${HOVER%,*})), y = $((wy + ${HOVER#*,})) })" >/dev/null
  sleep 1
fi
grim -o "$mon" "$out"
[ -n "$pid" ] && kill "$pid"
sleep 1
hyprctl output remove "$mon" >/dev/null
[ -n "${HOVER:-}" ] && hyprctl dispatch "hl.dsp.cursor.move({ x = ${back%,*}, y = ${back#*, } })" >/dev/null
echo "$out ($mon ws $ws, pid $pid)"
