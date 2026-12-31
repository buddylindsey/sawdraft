#!/bin/sh
set -eu
for kind in missing invalid; do
 pkill -x sawdraft || true
 gio launch /usr/share/applications/io.github.buddylindsey.sawdraft.desktop "/projects/$kind.cabinet"
 sleep 2
 w=$(xdotool search --name '^SawDraft$' | head -1)
 test -n "$w"
 for size in '1000 700' '1600 1000'; do
  set -- $size
  xdotool windowsize "$w" "$1" "$2" windowfocus "$w"
  sleep 1
  timeout 5 import -window "$w" "/evidence/$kind-$1.png"
 done
 test ! -e /projects/missing.cabinet
 test "$(cat /projects/invalid.cabinet)" = 'not a project'
done
