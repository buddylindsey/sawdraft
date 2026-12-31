#!/bin/sh
export DISPLAY=:99 HOME=/root XDG_RUNTIME_DIR=/tmp/runtime XDG_CURRENT_DESKTOP=GNOME GTK_USE_PORTAL=0 LIBGL_ALWAYS_SOFTWARE=1
mkdir -p "$XDG_RUNTIME_DIR" /root/.config/xdg-desktop-portal
chmod 700 "$XDG_RUNTIME_DIR"
printf '[preferred]\ndefault=gtk\n' > /root/.config/xdg-desktop-portal/portals.conf
Xvfb :99 -screen 0 1700x1100x24 > /evidence/xvfb.log 2>&1 &
exec dbus-run-session -- sh -c 'env > /tmp/session-env; /usr/libexec/xdg-desktop-portal-gtk > /evidence/portal-gtk.log 2>&1 & /usr/libexec/xdg-desktop-portal > /evidence/portal.log 2>&1 & sleep infinity'
