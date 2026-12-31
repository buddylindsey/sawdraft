#!/bin/sh
set -eu
phase=$1
{
cat /etc/os-release
dpkg-query -W sawdraft pcmanfm xdg-desktop-portal-gtk 2>/dev/null || true
printf 'JSON default: '; /evidence/ui.sh xdg-mime query default application/json
printf 'Association bytes: '; sha256sum /root/.config/mimeapps.list
printf 'Project bytes:\n'; find /projects -type f ! -name '*.sawdraft-lock' -exec sha256sum {} +
printf 'MIME types:\n'; /evidence/ui.sh gio info -a standard::content-type /projects/*
} > /evidence/phase-$phase.txt
