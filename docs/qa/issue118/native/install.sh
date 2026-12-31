#!/bin/sh
set -eu
mkdir -p /root/.config
printf '[Default Applications]\napplication/json=org.xfce.mousepad.desktop;\n' > /root/.config/mimeapps.list
/evidence/phase.sh before
printf '%s\n' 'path-include=/usr/share/doc/sawdraft' 'path-include=/usr/share/doc/sawdraft/*' > /etc/dpkg/dpkg.cfg.d/zz-sawdraft-qa
DEBIAN_FRONTEND=noninteractive apt-get install -y /evidence/packages/sawdraft_0.1.0~build.85c7c5b_amd64.deb
/evidence/phase.sh installed
