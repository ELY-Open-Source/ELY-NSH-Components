#!/bin/bash
# Runs follow.test.ts on Omarchy while switching official themes, light and dark, back to the starting theme.
set -u
cd "$(dirname "$0")/.."
hook="$HOME/.config/omarchy/hooks/theme-set.d/90-ely-nsh-ui"
start=$(cat "$HOME/.local/state/omarchy/current/theme.name")
log=.nsh/omarchy/log.txt
test -f "$hook" && { echo "hook file present before the test: $hook"; exit 1; }
mkdir -p .nsh/omarchy
nsh -v test .omarchy/follow.test.ts --target linux >"$log" 2>&1 &
tested=$!
until test -f "$hook"; do
  kill -0 "$tested" 2>/dev/null || { tail -20 "$log"; exit 1; }
  sleep 0.5
done
echo "hook file added"
for theme in catppuccin catppuccin-latte gruvbox flexoki-light nord rose-pine "$start"; do
  omarchy-theme-set "$theme" >/dev/null
  echo "set $theme, theme.name written at $(stat -c %.3Y "$HOME/.local/state/omarchy/current/theme.name")"
  sleep 2
done
wait "$tested"
status=$?
test -f "$hook" && echo "hook file left" || echo "hook file removed"
grep -E "ely::theme|switch [0-9]|✓|✗|tests:|^    " "$log"
exit "$status"
